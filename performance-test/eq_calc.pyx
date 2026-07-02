# cython: language_level=3, boundscheck=False, wraparound=False, cdivision=True, initializedcheck=False
"""Single-file Cython port of crab-poker's eq_calc (PLO equity by full enumeration).

Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
Lookup tables are generated at runtime (verified bit-exact against the Rust tables).
The hot path (table build, evaluator, enumeration) is fully C-typed; only argument
parsing and result printing use Python. Built as a standalone executable via
`cython --embed`, so it runs like the other ports: ./eq_calc_cy <hand1> <hand2> ...

Usage:  eq_calc_cy <hand1> <hand2> [hand3 ...] [-- <board>]
        each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)
"""
import sys

# hand-category constants (from evaluate.rs)
cdef int NO_PAIR = 0
cdef int ONE_PAIR = 1
cdef int TWO_PAIR = 4
cdef int THREE_OF_A_KIND = 5
cdef int STRAIGHT = 7
cdef int FLUSH = 8
cdef int FULL_HOUSE = 9
cdef int FOUR_OF_A_KIND = 10
cdef int STRAIGHT_FLUSH = 11

cdef int VSHIFT = 24
cdef int MAJOR_SHIFT = 20
cdef int MINOR_SHIFT = 16

cdef int RANK_COUNT = 13
cdef int MAX_HANDS = 16

# lookup tables (generated, equal to the Rust constants)
cdef int N_TBL[8192]
cdef int TR_TBL[8192]
cdef int BR_TBL[8192]
cdef int T5_TBL[8192]
cdef int T3_TBL[8192]
cdef int ST_TBL[8192]

cdef int[10][3] BOARD_TRIPLES = [
    [0, 1, 2], [0, 1, 3], [0, 1, 4], [0, 2, 3], [0, 2, 4],
    [0, 3, 4], [1, 2, 3], [1, 2, 4], [1, 3, 4], [2, 3, 4],
]


cdef void build_tables() noexcept:
    cdef int m, b, c, t5v, t3v, high, j, need, s, wheel
    for m in range(8192):
        c = 0
        for b in range(13):
            if m & (1 << b):
                c += 1
        N_TBL[m] = c

        TR_TBL[m] = -1
        BR_TBL[m] = -1
        if m:
            for b in range(12, -1, -1):
                if m & (1 << b):
                    TR_TBL[m] = b
                    break
            for b in range(13):
                if m & (1 << b):
                    BR_TBL[m] = b
                    break

        t5v = 0
        t3v = 0
        c = 0
        for b in range(12, -1, -1):
            if m & (1 << b):
                if c < 5:
                    t5v |= 1 << b
                if c < 3:
                    t3v |= 1 << b
                c += 1
        T5_TBL[m] = t5v
        T3_TBL[m] = t3v

        s = 0
        for high in range(12, 3, -1):
            need = 0
            for j in range(5):
                need |= 1 << (high - j)
            if (m & need) == need:
                s = high
                break
        if s == 0:
            wheel = (1 << 12) | (1 << 3) | (1 << 2) | (1 << 1) | (1 << 0)
            if (m & wheel) == wheel:
                s = 3
        ST_TBL[m] = s


cdef int evaluate_high(unsigned long long hand) noexcept:
    cdef int clubs = <int>hand & 0x1FFF
    cdef int diamonds = <int>(hand >> 13) & 0x1FFF
    cdef int hearts = <int>(hand >> 26) & 0x1FFF
    cdef int spades = <int>(hand >> 39) & 0x1FFF

    cdef int rankmask = clubs | diamonds | hearts | spades
    cdef int irank = rankmask

    cdef int n_clubs = N_TBL[clubs]
    cdef int n_diamonds = N_TBL[diamonds]
    cdef int n_hearts = N_TBL[hearts]
    cdef int n_spades = N_TBL[spades]

    cdef int sranks, suit_index, strval, ncards, ndups
    cdef int two_mask, topind, botind, kicker, kickers, kbits, three_mask, four_mask

    if N_TBL[irank] >= 5:
        sranks = 0
        suit_index = -1
        if n_clubs >= 5:
            suit_index = 0
            sranks = clubs
        elif n_diamonds >= 5:
            suit_index = 1
            sranks = diamonds
        elif n_hearts >= 5:
            suit_index = 2
            sranks = hearts
        elif n_spades >= 5:
            suit_index = 3
            sranks = spades
        if suit_index >= 0:
            strval = ST_TBL[sranks]
            if strval > 0:
                return (STRAIGHT_FLUSH << VSHIFT) ^ (strval << MAJOR_SHIFT)
            return (FLUSH << VSHIFT) ^ T5_TBL[sranks]
        strval = ST_TBL[rankmask]
        if strval > 0:
            return (STRAIGHT << VSHIFT) ^ (strval << MAJOR_SHIFT)

    ncards = n_clubs + n_diamonds + n_hearts + n_spades
    ndups = ncards - N_TBL[irank]

    if ndups == 0:
        return (NO_PAIR << VSHIFT) ^ T5_TBL[irank]
    elif ndups == 1:
        two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
        topind = TR_TBL[two_mask]
        kickers = T3_TBL[rankmask ^ (0x01 << topind)]
        return (ONE_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kickers
    elif ndups == 2:
        two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
        if two_mask > 0:
            topind = TR_TBL[two_mask]
            botind = BR_TBL[two_mask]
            kicker = TR_TBL[rankmask ^ two_mask]
            if kicker >= 0:
                return ((TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT)
                        ^ (botind << MINOR_SHIFT) ^ (0x01 << kicker))
            return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)
        else:
            three_mask = (((clubs & diamonds) | (hearts & spades))
                          & ((clubs & hearts) | (diamonds & spades)))
            topind = TR_TBL[three_mask]
            kickers = rankmask ^ (0x01 << topind)
            kbits = 0
            if kickers > 0:
                kbits = 0x01 << TR_TBL[kickers]
            if kbits >= 0 and (kickers ^ kbits) > 0:
                kbits ^= 0x01 << TR_TBL[kickers ^ kbits]
            return (THREE_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kbits
    else:
        four_mask = clubs & diamonds & hearts & spades
        if four_mask > 0:
            topind = TR_TBL[four_mask]
            kicker = TR_TBL[rankmask ^ (0x01 << topind)]
            if kicker >= 0:
                return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (0x01 << kicker)
            return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT)

        two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
        if N_TBL[two_mask] != ndups:
            three_mask = (((clubs & diamonds) | (hearts & spades))
                          & ((clubs & hearts) | (diamonds & spades)))
            topind = TR_TBL[three_mask]
            if two_mask > 0:
                botind = TR_TBL[two_mask]
                return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)
            else:
                botind = TR_TBL[three_mask ^ (0x01 << topind)]
                return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)

        topind = TR_TBL[two_mask]
        botind = TR_TBL[two_mask ^ (0x01 << topind)]
        kicker = TR_TBL[rankmask ^ (0x01 << topind) ^ (0x01 << botind)]
        if kicker >= 0:
            return ((TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT)
                    ^ (botind << MINOR_SHIFT) ^ (0x01 << kicker))
        return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)


# ---- card / hand parsing (Python; off the hot path) ----
_RANKS = {"2": 0, "3": 1, "4": 2, "5": 3, "6": 4, "7": 5, "8": 6, "9": 7,
          "T": 8, "J": 9, "Q": 10, "K": 11, "A": 12}
_SUITS = {"c": 0, "d": 1, "h": 2, "s": 3}


def parse_cards(s):
    out = []
    for i in range(len(s) // 2):
        rank = _RANKS[s[2 * i].upper()]
        suit = _SUITS[s[2 * i + 1].lower()]
        out.append(1 << (rank + suit * RANK_COUNT))
    return out


cdef list run(list hands_py, list board_py):
    cdef int nhands = len(hands_py)
    cdef int board_len = len(board_py)

    cdef unsigned long long combos[16][10]
    cdef int ncombos[16]
    cdef unsigned long long deck[52]
    cdef unsigned long long encoded[5]
    cdef unsigned long long board_masks[10]
    cdef double results[16]
    cdef int evals[16]
    cdef int idx[5]

    cdef unsigned long long known = 0
    cdef unsigned long long bit
    cdef int h, i, j, cc, m, si, rank, dn, need, p, bi
    cdef int overall_max, winner, best, v
    cdef double shares, board_count

    # build the two-card combos for each hand and accumulate the known-card mask
    for h in range(nhands):
        cards = hands_py[h]
        m = len(cards)
        cc = 0
        for i in range(m):
            for j in range(i + 1, m):
                combos[h][cc] = <unsigned long long>cards[i] | <unsigned long long>cards[j]
                cc += 1
        ncombos[h] = cc
        for i in range(m):
            known |= <unsigned long long>cards[i]
    for i in range(board_len):
        known |= <unsigned long long>board_py[i]

    # build the deck (Spades, Diamonds, Hearts, Clubs — matches Rust order)
    dn = 0
    cdef int suits[4]
    suits[0] = 3
    suits[1] = 1
    suits[2] = 2
    suits[3] = 0
    for si in range(4):
        for rank in range(13):
            bit = <unsigned long long>1 << (rank + suits[si] * 13)
            if known & bit == 0:
                deck[dn] = bit
                dn += 1

    need = 5 - board_len
    for h in range(nhands):
        results[h] = 0.0
    board_count = 0.0
    for i in range(board_len):
        encoded[i] = <unsigned long long>board_py[i]
    for i in range(need):
        idx[i] = i

    cdef bint done = need > dn
    while not done:
        for i in range(need):
            encoded[board_len + i] = deck[idx[i]]

        for i in range(10):
            board_masks[i] = (encoded[BOARD_TRIPLES[i][0]]
                              | encoded[BOARD_TRIPLES[i][1]]
                              | encoded[BOARD_TRIPLES[i][2]])

        overall_max = 0
        shares = 0.0
        winner = 0
        for h in range(nhands):
            best = 0
            for bi in range(10):
                for j in range(ncombos[h]):
                    v = evaluate_high(board_masks[bi] | combos[h][j])
                    if v > best:
                        best = v
            evals[h] = best
            if best > overall_max:
                overall_max = best
                shares = 1.0
                winner = h
            elif best == overall_max:
                shares += 1.0

        if shares == 1.0:
            results[winner] += 1.0
        else:
            for h in range(nhands):
                if evals[h] == overall_max:
                    results[h] += 1.0 / shares
        board_count += 1.0

        # advance the odometer to the next combination, or stop
        p = need - 1
        while p >= 0 and idx[p] == dn - need + p:
            p -= 1
        if p < 0:
            done = True
        else:
            idx[p] += 1
            for i in range(p + 1, need):
                idx[i] = idx[i - 1] + 1

    return [results[h] / board_count for h in range(nhands)]


def main():
    args = sys.argv[1:]
    board_str = ""
    if "--" in args:
        k = args.index("--")
        board_str = args[k + 1] if k + 1 < len(args) else ""
        args = args[:k]
    if len(args) < 2:
        sys.stderr.write("usage: eq_calc_cy <hand1> <hand2> [hand3 ...] [-- <board>]\n")
        sys.exit(1)

    build_tables()
    hands = [parse_cards(a) for a in args]
    board = parse_cards(board_str) if board_str else []
    results = run(hands, board)
    print(" ".join("%.16f" % r for r in results))


main()
