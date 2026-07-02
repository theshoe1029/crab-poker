// Single-file C++ port of crab-poker's eq_calc (PLO equity by full enumeration).
//
// Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
// Lookup tables are generated at runtime (verified bit-exact against the Rust tables).
// No external libraries (just the C++ standard library).
//
// Usage:  eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]
//         each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)

#include <cstdint>
#include <cstdio>
#include <string>
#include <vector>
#include <array>
#include <cctype>

static constexpr int RANK_COUNT = 13;

// hand-category constants (from evaluate.rs)
static constexpr int NO_PAIR = 0;
static constexpr int ONE_PAIR = 1;
static constexpr int TWO_PAIR = 4;
static constexpr int THREE_OF_A_KIND = 5;
static constexpr int STRAIGHT = 7;
static constexpr int FLUSH = 8;
static constexpr int FULL_HOUSE = 9;
static constexpr int FOUR_OF_A_KIND = 10;
static constexpr int STRAIGHT_FLUSH = 11;

static constexpr int VSHIFT = 24;
static constexpr int MAJOR_SHIFT = 20;
static constexpr int MINOR_SHIFT = 16;

// lookup tables (generated, equal to the Rust constants)
static std::array<int, 8192> N_TBL, TR_TBL, BR_TBL, T5_TBL, T3_TBL, ST_TBL;

static void build_tables() {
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

// card / hand parsing
static int rank_of(char c) {
    switch (std::toupper((unsigned char)c)) {
        case '2': return 0; case '3': return 1; case '4': return 2; case '5': return 3;
        case '6': return 4; case '7': return 5; case '8': return 6; case '9': return 7;
        case 'T': return 8; case 'J': return 9; case 'Q': return 10; case 'K': return 11;
        case 'A': return 12; default: return -1;
    }
}
static int suit_of(char c) {
    switch (std::tolower((unsigned char)c)) {
        case 'c': return 0; case 'd': return 1; case 'h': return 2; case 's': return 3;
        default: return -1;
    }
}
static uint64_t encode_card(char r, char s) {
    return (uint64_t)1 << (rank_of(r) + suit_of(s) * RANK_COUNT);
}
static std::vector<uint64_t> parse_cards(const std::string& s) {
    std::vector<uint64_t> out;
    for (size_t i = 0; i + 1 < s.size(); i += 2) out.push_back(encode_card(s[i], s[i + 1]));
    return out;
}

static const int BOARD_TRIPLES[10][3] = {
    {0,1,2},{0,1,3},{0,1,4},{0,2,3},{0,2,4},
    {0,3,4},{1,2,3},{1,2,4},{1,3,4},{2,3,4},
};

static std::vector<uint64_t> hand_combos(const std::vector<uint64_t>& cards) {
    std::vector<uint64_t> out;
    for (size_t i = 0; i < cards.size(); ++i)
        for (size_t j = i + 1; j < cards.size(); ++j)
            out.push_back(cards[i] | cards[j]);
    return out;
}

static std::vector<uint64_t> build_deck(uint64_t known) {
    std::vector<uint64_t> deck;
    int suits[4] = {3, 1, 2, 0}; // Spades, Diamonds, Hearts, Clubs (matches Rust order)
    for (int si = 0; si < 4; ++si)
        for (int rank = 0; rank < 13; ++rank) {
            uint64_t bit = (uint64_t)1 << (rank + suits[si] * RANK_COUNT);
            if ((known & bit) == 0) deck.push_back(bit);
        }
    return deck;
}

static std::vector<double> eq_calc(const std::vector<std::vector<uint64_t>>& hands,
                                   const std::vector<uint64_t>& board) {
    std::vector<std::vector<uint64_t>> combos;
    uint64_t known = 0;
    for (const auto& h : hands) {
        combos.push_back(hand_combos(h));
        for (uint64_t b : h) known |= b;
    }
    for (uint64_t b : board) known |= b;
    std::vector<uint64_t> deck = build_deck(known);

    int nhands = (int)hands.size();
    std::vector<double> results(nhands, 0.0);
    double board_count = 0.0;
    int need = 5 - (int)board.size();
    int dn = (int)deck.size();

    std::vector<int> idx(need);
    std::vector<int> evals(nhands);
    uint64_t encoded[5];
    for (int i = 0; i < (int)board.size(); ++i) encoded[i] = board[i];

    // odometer iteration over all combinations of `need` deck cards
    for (int i = 0; i < need; ++i) idx[i] = i;
    bool done = (need > dn);
    while (!done) {
        for (int i = 0; i < need; ++i) encoded[board.size() + i] = deck[idx[i]];

        uint64_t board_masks[10];
        for (int i = 0; i < 10; ++i)
            board_masks[i] = encoded[BOARD_TRIPLES[i][0]] | encoded[BOARD_TRIPLES[i][1]]
                             | encoded[BOARD_TRIPLES[i][2]];

        int overall_max = 0;
        double shares = 0.0;
        int winner = 0;
        for (int h = 0; h < nhands; ++h) {
            int best = 0;
            const auto& hc = combos[h];
            for (int bi = 0; bi < 10; ++bi) {
                uint64_t bm = board_masks[bi];
                for (uint64_t combo : hc) {
                    int v = evaluate_high(bm | combo);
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

        // advance odometer
        int p = need - 1;
        while (p >= 0 && idx[p] == dn - need + p) --p;
        if (p < 0) { done = true; }
        else {
            ++idx[p];
            for (int i = p + 1; i < need; ++i) idx[i] = idx[i - 1] + 1;
        }
    }

    for (int h = 0; h < nhands; ++h) results[h] /= board_count;
    return results;
}

int main(int argc, char** argv) {
    build_tables();

    std::vector<std::string> args(argv + 1, argv + argc);
    std::string board_str;
    for (size_t i = 0; i < args.size(); ++i) {
        if (args[i] == "--") {
            if (i + 1 < args.size()) board_str = args[i + 1];
            args.resize(i);
            break;
        }
    }
    if (args.size() < 2) {
        std::fprintf(stderr, "usage: eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]\n");
        return 1;
    }

    std::vector<std::vector<uint64_t>> hands;
    for (const auto& a : args) hands.push_back(parse_cards(a));
    std::vector<uint64_t> board = board_str.empty() ? std::vector<uint64_t>() : parse_cards(board_str);

    std::vector<double> results = eq_calc(hands, board);
    for (size_t i = 0; i < results.size(); ++i) {
        std::printf("%.16f%s", results[i], i + 1 < results.size() ? " " : "\n");
    }
    return 0;
}
