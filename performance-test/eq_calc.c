/* Single-file pure C port of crab-poker's eq_calc (PLO equity by full enumeration).
 *
 * Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
 * Lookup tables are generated at runtime (verified bit-exact against the Rust tables).
 * No external libraries (C standard library only).
 *
 * Usage:  eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]
 *         each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#define RANK_COUNT 13

/* hand-category constants (from evaluate.rs) */
#define NO_PAIR 0
#define ONE_PAIR 1
#define TWO_PAIR 4
#define THREE_OF_A_KIND 5
#define STRAIGHT 7
#define FLUSH 8
#define FULL_HOUSE 9
#define FOUR_OF_A_KIND 10
#define STRAIGHT_FLUSH 11

#define VSHIFT 24
#define MAJOR_SHIFT 20
#define MINOR_SHIFT 16

#define MAX_HANDS 16

/* lookup tables (generated, equal to the Rust constants) */
static int N_TBL[8192], TR_TBL[8192], BR_TBL[8192], T5_TBL[8192], T3_TBL[8192], ST_TBL[8192];

static void build_tables(void) {
    for (int m = 0; m < 8192; ++m) {
        N_TBL[m] = __builtin_popcount((unsigned)m);
        TR_TBL[m] = m ? 31 - __builtin_clz((unsigned)m) : -1;
        BR_TBL[m] = m ? __builtin_ctz((unsigned)m) : -1;
        int t5 = 0, t3 = 0, c = 0;
        for (int b = 12; b >= 0; --b) {
            if (m & (1 << b)) {
                if (c < 5) t5 |= 1 << b;
                if (c < 3) t3 |= 1 << b;
                ++c;
            }
        }
        T5_TBL[m] = t5;
        T3_TBL[m] = t3;
        int s = 0;
        for (int high = 12; high >= 4; --high) {
            int need = 0;
            for (int j = 0; j < 5; ++j) need |= 1 << (high - j);
            if ((m & need) == need) { s = high; break; }
        }
        if (s == 0) {
            int wheel = (1 << 12) | (1 << 3) | (1 << 2) | (1 << 1) | (1 << 0);
            if ((m & wheel) == wheel) s = 3;
        }
        ST_TBL[m] = s;
    }
}

static inline int evaluate_high(uint64_t hand) {
    int clubs = (int)(hand) & 0x1FFF;
    int diamonds = (int)(hand >> 13) & 0x1FFF;
    int hearts = (int)(hand >> 26) & 0x1FFF;
    int spades = (int)(hand >> 39) & 0x1FFF;

    int rankmask = clubs | diamonds | hearts | spades;
    int irank = rankmask;

    int n_clubs = N_TBL[clubs];
    int n_diamonds = N_TBL[diamonds];
    int n_hearts = N_TBL[hearts];
    int n_spades = N_TBL[spades];

    if (N_TBL[irank] >= 5) {
        int sranks = 0;
        int suit_index = -1;
        if (n_clubs >= 5) { suit_index = 0; sranks = clubs; }
        else if (n_diamonds >= 5) { suit_index = 1; sranks = diamonds; }
        else if (n_hearts >= 5) { suit_index = 2; sranks = hearts; }
        else if (n_spades >= 5) { suit_index = 3; sranks = spades; }
        if (suit_index >= 0) {
            int strval = ST_TBL[sranks];
            if (strval > 0) return (STRAIGHT_FLUSH << VSHIFT) ^ (strval << MAJOR_SHIFT);
            return (FLUSH << VSHIFT) ^ T5_TBL[sranks];
        }
        int strval = ST_TBL[rankmask];
        if (strval > 0) return (STRAIGHT << VSHIFT) ^ (strval << MAJOR_SHIFT);
    }

    int ncards = n_clubs + n_diamonds + n_hearts + n_spades;
    int ndups = ncards - N_TBL[irank];

    if (ndups == 0) {
        return (NO_PAIR << VSHIFT) ^ T5_TBL[irank];
    } else if (ndups == 1) {
        int two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        int topind = TR_TBL[two_mask];
        int kickers = T3_TBL[rankmask ^ (0x01 << topind)];
        return (ONE_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kickers;
    } else if (ndups == 2) {
        int two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        if (two_mask > 0) {
            int topind = TR_TBL[two_mask];
            int botind = BR_TBL[two_mask];
            int kicker = TR_TBL[rankmask ^ two_mask];
            if (kicker >= 0) {
                return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT)
                       ^ (botind << MINOR_SHIFT) ^ (0x01 << kicker);
            }
            return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
        } else {
            int three_mask = ((clubs & diamonds) | (hearts & spades))
                             & ((clubs & hearts) | (diamonds & spades));
            int topind = TR_TBL[three_mask];
            int kickers = rankmask ^ (0x01 << topind);
            int kbits = 0;
            if (kickers > 0) kbits = 0x01 << TR_TBL[kickers];
            if (kbits >= 0 && ((kickers ^ kbits) > 0)) {
                kbits ^= 0x01 << TR_TBL[kickers ^ kbits];
            }
            return (THREE_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kbits;
        }
    } else {
        int four_mask = clubs & diamonds & hearts & spades;
        if (four_mask > 0) {
            int topind = TR_TBL[four_mask];
            int kicker = rankmask ^ (0x01 << topind);
            kicker = TR_TBL[kicker];
            if (kicker >= 0) {
                return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (0x01 << kicker);
            }
            return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT);
        }

        int two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        if (N_TBL[two_mask] != ndups) {
            int three_mask = ((clubs & diamonds) | (hearts & spades))
                             & ((clubs & hearts) | (diamonds & spades));
            int topind = TR_TBL[three_mask];
            if (two_mask > 0) {
                int botind = TR_TBL[two_mask];
                return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
            } else {
                int botind = TR_TBL[three_mask ^ (0x01 << topind)];
                return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
            }
        }

        int topind = TR_TBL[two_mask];
        int botind = TR_TBL[two_mask ^ (0x01 << topind)];
        int kicker = rankmask ^ (0x01 << topind) ^ (0x01 << botind);
        kicker = TR_TBL[kicker];
        if (kicker >= 0) {
            return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT)
                   ^ (botind << MINOR_SHIFT) ^ (0x01 << kicker);
        }
        return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
    }
}

/* card / hand parsing */
static int rank_of(char c) {
    switch (toupper((unsigned char)c)) {
        case '2': return 0; case '3': return 1; case '4': return 2; case '5': return 3;
        case '6': return 4; case '7': return 5; case '8': return 6; case '9': return 7;
        case 'T': return 8; case 'J': return 9; case 'Q': return 10; case 'K': return 11;
        case 'A': return 12; default: return -1;
    }
}
static int suit_of(char c) {
    switch (tolower((unsigned char)c)) {
        case 'c': return 0; case 'd': return 1; case 'h': return 2; case 's': return 3;
        default: return -1;
    }
}
static uint64_t encode_card(char r, char s) {
    return (uint64_t)1 << (rank_of(r) + suit_of(s) * RANK_COUNT);
}
/* parse a hand string into encoded card bits; returns number of cards parsed */
static int parse_cards(const char *s, uint64_t *out) {
    int n = 0;
    size_t len = strlen(s);
    for (size_t i = 0; i + 1 < len; i += 2) out[n++] = encode_card(s[i], s[i + 1]);
    return n;
}

static const int BOARD_TRIPLES[10][3] = {
    {0,1,2},{0,1,3},{0,1,4},{0,2,3},{0,2,4},
    {0,3,4},{1,2,3},{1,2,4},{1,3,4},{2,3,4},
};

int main(int argc, char **argv) {
    build_tables();

    /* split args into hands and an optional board after "--" */
    char *hand_args[MAX_HANDS];
    int nhands = 0;
    const char *board_str = NULL;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--") == 0) {
            if (i + 1 < argc) board_str = argv[i + 1];
            break;
        }
        if (nhands < MAX_HANDS) hand_args[nhands++] = argv[i];
    }
    if (nhands < 2) {
        fprintf(stderr, "usage: eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]\n");
        return 1;
    }

    /* parse hands and their 2-card combos */
    uint64_t cards[MAX_HANDS][8];
    int ncards[MAX_HANDS];
    uint64_t combos[MAX_HANDS][16];
    int ncombos[MAX_HANDS];
    uint64_t known = 0;
    for (int h = 0; h < nhands; ++h) {
        ncards[h] = parse_cards(hand_args[h], cards[h]);
        int c = 0;
        for (int i = 0; i < ncards[h]; ++i) {
            for (int j = i + 1; j < ncards[h]; ++j) combos[h][c++] = cards[h][i] | cards[h][j];
            known |= cards[h][i];
        }
        ncombos[h] = c;
    }

    /* parse board */
    uint64_t board[5];
    int nboard = 0;
    if (board_str) {
        nboard = parse_cards(board_str, board);
        for (int i = 0; i < nboard; ++i) known |= board[i];
    }

    /* build the remaining deck */
    uint64_t deck[52];
    int dn = 0;
    int suits[4] = {3, 1, 2, 0}; /* Spades, Diamonds, Hearts, Clubs (matches Rust order) */
    for (int si = 0; si < 4; ++si)
        for (int rank = 0; rank < 13; ++rank) {
            uint64_t bit = (uint64_t)1 << (rank + suits[si] * RANK_COUNT);
            if ((known & bit) == 0) deck[dn++] = bit;
        }

    /* full enumeration over all combinations of `need` deck cards (odometer) */
    double results[MAX_HANDS] = {0};
    double board_count = 0.0;
    int need = 5 - nboard;
    int idx[5];
    int evals[MAX_HANDS];
    uint64_t encoded[5];
    for (int i = 0; i < nboard; ++i) encoded[i] = board[i];

    for (int i = 0; i < need; ++i) idx[i] = i;
    int done = (need > dn);
    while (!done) {
        for (int i = 0; i < need; ++i) encoded[nboard + i] = deck[idx[i]];

        uint64_t board_masks[10];
        for (int i = 0; i < 10; ++i)
            board_masks[i] = encoded[BOARD_TRIPLES[i][0]] | encoded[BOARD_TRIPLES[i][1]]
                             | encoded[BOARD_TRIPLES[i][2]];

        int overall_max = 0;
        double shares = 0.0;
        int winner = 0;
        for (int h = 0; h < nhands; ++h) {
            int best = 0;
            for (int bi = 0; bi < 10; ++bi) {
                uint64_t bm = board_masks[bi];
                for (int ci = 0; ci < ncombos[h]; ++ci) {
                    int v = evaluate_high(bm | combos[h][ci]);
                    if (v > best) best = v;
                }
            }
            evals[h] = best;
            if (best > overall_max) { overall_max = best; shares = 1.0; winner = h; }
            else if (best == overall_max) shares += 1.0;
        }

        if (shares == 1.0) {
            results[winner] += 1.0;
        } else {
            for (int h = 0; h < nhands; ++h)
                if (evals[h] == overall_max) results[h] += 1.0 / shares;
        }
        board_count += 1.0;

        /* advance odometer */
        int p = need - 1;
        while (p >= 0 && idx[p] == dn - need + p) --p;
        if (p < 0) { done = 1; }
        else {
            ++idx[p];
            for (int i = p + 1; i < need; ++i) idx[i] = idx[i - 1] + 1;
        }
    }

    for (int h = 0; h < nhands; ++h) {
        printf("%.16f%s", results[h] / board_count, h + 1 < nhands ? " " : "\n");
    }
    return 0;
}
