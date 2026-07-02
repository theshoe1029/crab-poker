#!/usr/bin/env python3
"""Single-file Python port of crab-poker's eq_calc (PLO equity by full enumeration).

Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
Lookup tables are generated at runtime (verified bit-exact against the Rust tables).
No external libraries.

Usage:  eq_calc.py <hand1> <hand2> [hand3 ...] [-- <board>]
        each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)
"""
import sys
from itertools import combinations

RANK_COUNT = 13

# ---- hand-category constants (from evaluate.rs) ----
NO_PAIR = 0
ONE_PAIR = 1
TWO_PAIR = 4
THREE_OF_A_KIND = 5
STRAIGHT = 7
FLUSH = 8
FULL_HOUSE = 9
FOUR_OF_A_KIND = 10
STRAIGHT_FLUSH = 11

VSHIFT = 24
MAJOR_SHIFT = 20
MINOR_SHIFT = 16

# ---- lookup tables (generated, equal to the Rust constants) ----
def _build_tables():
    n = 8192
    N = [0] * n            # popcount of a 13-bit rank mask
    TR = [-1] * n          # index of highest set bit, -1 if none
    BR = [-1] * n          # index of lowest set bit, -1 if none
    T5 = [0] * n           # bitmask of the top five ranks
    T3 = [0] * n           # bitmask of the top three ranks
    ST = [0] * n           # high-card rank of a straight, 0 if none (wheel -> 3)
    for m in range(n):
        N[m] = bin(m).count("1")
        TR[m] = m.bit_length() - 1 if m else -1
        BR[m] = (m & -m).bit_length() - 1 if m else -1
        top = c = 0
        for b in range(12, -1, -1):
            if m & (1 << b):
                if c < 5:
                    top |= 1 << b
                c += 1
        # recompute top3/top5 cleanly
        t5 = t3 = c = 0
        for b in range(12, -1, -1):
            if m & (1 << b):
                if c < 5:
                    t5 |= 1 << b
                if c < 3:
                    t3 |= 1 << b
                c += 1
        T5[m] = t5
        T3[m] = t3
        s = 0
        for high in range(12, 3, -1):
            need = 0
            for j in range(5):
                need |= 1 << (high - j)
            if (m & need) == need:
                s = high
                break
        else:
            wheel = (1 << 12) | (1 << 3) | (1 << 2) | (1 << 1) | (1 << 0)
            if (m & wheel) == wheel:
                s = 3
        ST[m] = s
    return N, TR, BR, T5, T3, ST

N_TBL, TR_TBL, BR_TBL, T5_TBL, T3_TBL, ST_TBL = _build_tables()


def evaluate_high(hand):
    clubs = hand & 0x1FFF
    diamonds = (hand >> 13) & 0x1FFF
    hearts = (hand >> 26) & 0x1FFF
    spades = (hand >> 39) & 0x1FFF

    rankmask = clubs | diamonds | hearts | spades
    irank = rankmask

    n_clubs = N_TBL[clubs]
    n_diamonds = N_TBL[diamonds]
    n_hearts = N_TBL[hearts]
    n_spades = N_TBL[spades]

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
            kicker = rankmask ^ (0x01 << topind)
            kicker = TR_TBL[kicker]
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
        kicker = rankmask ^ (0x01 << topind) ^ (0x01 << botind)
        kicker = TR_TBL[kicker]
        if kicker >= 0:
            return ((TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT)
                    ^ (botind << MINOR_SHIFT) ^ (0x01 << kicker))
        return (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)


# ---- card / hand parsing ----
_RANKS = {"2": 0, "3": 1, "4": 2, "5": 3, "6": 4, "7": 5, "8": 6, "9": 7,
          "T": 8, "J": 9, "Q": 10, "K": 11, "A": 12}
_SUITS = {"c": 0, "d": 1, "h": 2, "s": 3}


def encode_card(s):
    rank = _RANKS[s[0].upper()]
    suit = _SUITS[s[1].lower()]
    return 1 << (rank + suit * RANK_COUNT)


def parse_cards(s):
    return [encode_card(s[2 * i:2 * i + 2]) for i in range(len(s) // 2)]


BOARD_TRIPLES = [
    (0, 1, 2), (0, 1, 3), (0, 1, 4), (0, 2, 3), (0, 2, 4),
    (0, 3, 4), (1, 2, 3), (1, 2, 4), (1, 3, 4), (2, 3, 4),
]


def hand_combos(cards):
    return [a | b for a, b in combinations(cards, 2)]


def build_deck(known_mask):
    deck = []
    for suit in (3, 1, 2, 0):  # Spades, Diamonds, Hearts, Clubs (matches Rust order)
        for rank in range(13):
            bit = 1 << (rank + suit * RANK_COUNT)
            if known_mask & bit == 0:
                deck.append(bit)
    return deck


def eq_calc(hands, board):
    combos = [hand_combos(c) for c in hands]
    known = 0
    for c in hands:
        for b in c:
            known |= b
    for b in board:
        known |= b
    deck = build_deck(known)
    nhands = len(hands)
    results = [0.0] * nhands
    board_count = 0.0
    need = 5 - len(board)

    triples = BOARD_TRIPLES
    ev = evaluate_high

    for draw in combinations(deck, need):
        encoded = list(board) + list(draw)
        board_masks = [encoded[t0] | encoded[t1] | encoded[t2] for (t0, t1, t2) in triples]

        evals = [0] * nhands
        overall_max = 0
        shares = 0.0
        winner = 0
        for i in range(nhands):
            best = 0
            hc = combos[i]
            for bm in board_masks:
                for combo in hc:
                    v = ev(bm | combo)
                    if v > best:
                        best = v
            evals[i] = best
            if best > overall_max:
                overall_max = best
                shares = 1.0
                winner = i
            elif best == overall_max:
                shares += 1.0

        if shares == 1.0:
            results[winner] += 1.0
        else:
            for i in range(nhands):
                if evals[i] == overall_max:
                    results[i] += 1.0 / shares
        board_count += 1.0

    return [r / board_count for r in results]


def main(argv):
    args = argv[1:]
    board_str = ""
    if "--" in args:
        idx = args.index("--")
        board_str = args[idx + 1] if idx + 1 < len(args) else ""
        args = args[:idx]
    if len(args) < 2:
        sys.stderr.write("usage: eq_calc.py <hand1> <hand2> [hand3 ...] [-- <board>]\n")
        return 1
    hands = [parse_cards(a) for a in args]
    board = parse_cards(board_str) if board_str else []
    results = eq_calc(hands, board)
    print(" ".join(f"{r:.16f}" for r in results))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
