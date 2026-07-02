// Single-file Rust port of crab-poker's eq_calc (PLO equity by full enumeration).
//
// Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
// The original evaluator drives six 8192-entry lookup tables; this version replaces
// them with direct bit math (popcount / leading- & trailing-zero counts / a few
// shifts), so it is table-free and standalone. Bit-exact with the real library.
// Build with `rustc -O eq_calc.rs -o eq_calc_rust` (std only, no external crates).
//
// Usage:  eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]
//         each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)

const RANK_COUNT: i32 = 13;

// hand-category constants (from evaluate.rs)
const NO_PAIR: i32 = 0;
const ONE_PAIR: i32 = 1;
const TWO_PAIR: i32 = 4;
const THREE_OF_A_KIND: i32 = 5;
const STRAIGHT: i32 = 7;
const FLUSH: i32 = 8;
const FULL_HOUSE: i32 = 9;
const FOUR_OF_A_KIND: i32 = 10;
const STRAIGHT_FLUSH: i32 = 11;

const VSHIFT: i32 = 24;
const MAJOR_SHIFT: i32 = 20;
const MINOR_SHIFT: i32 = 16;

const TBL_SIZE: usize = 8192;

// Lookup tables (generated, equal to the Rust constants). Boxed so the ~196 KB
// of tables live on the heap rather than the stack.
struct Tables {
    n: Box<[i32]>,  // popcount of the rank mask
    tr: Box<[i32]>, // index of the top (highest) set rank bit, -1 if none
    br: Box<[i32]>, // index of the bottom (lowest) set rank bit, -1 if none
    t5: Box<[i32]>, // mask of the top five set rank bits
    t3: Box<[i32]>, // mask of the top three set rank bits
    st: Box<[i32]>, // straight: high rank of the best 5-in-a-row, else 0
}

impl Tables {
    fn build() -> Self {
        let mut n = vec![0i32; TBL_SIZE];
        let mut tr = vec![0i32; TBL_SIZE];
        let mut br = vec![0i32; TBL_SIZE];
        let mut t5 = vec![0i32; TBL_SIZE];
        let mut t3 = vec![0i32; TBL_SIZE];
        let mut st = vec![0i32; TBL_SIZE];

        for m in 0..TBL_SIZE {
            let mu = m as u32;
            n[m] = mu.count_ones() as i32;
            if m != 0 {
                tr[m] = 31 - mu.leading_zeros() as i32;
                br[m] = mu.trailing_zeros() as i32;
            } else {
                tr[m] = -1;
                br[m] = -1;
            }

            let (mut t5v, mut t3v, mut c) = (0, 0, 0);
            for b in (0..=12).rev() {
                if m & (1 << b) != 0 {
                    if c < 5 {
                        t5v |= 1 << b;
                    }
                    if c < 3 {
                        t3v |= 1 << b;
                    }
                    c += 1;
                }
            }
            t5[m] = t5v;
            t3[m] = t3v;

            let mut s = 0;
            for high in (4..=12).rev() {
                let mut need = 0;
                for j in 0..5 {
                    need |= 1 << (high - j);
                }
                if m & need == need {
                    s = high;
                    break;
                }
            }
            if s == 0 {
                let wheel = (1 << 12) | (1 << 3) | (1 << 2) | (1 << 1) | (1 << 0);
                if m & wheel == wheel {
                    s = 3;
                }
            }
            st[m] = s;
        }

        Tables {
            n: n.into_boxed_slice(),
            tr: tr.into_boxed_slice(),
            br: br.into_boxed_slice(),
            t5: t5.into_boxed_slice(),
            t3: t3.into_boxed_slice(),
            st: st.into_boxed_slice(),
        }
    }
}

// All rank-mask indices are 13-bit values (< 8192) by construction, so the
// table lookups in the hot path are provably in bounds; skip the checks.
macro_rules! at {
    ($tbl:expr, $i:expr) => {
        unsafe { *$tbl.get_unchecked($i as usize) }
    };
}

#[inline]
fn evaluate_high(t: &Tables, hand: u64) -> i32 {
    let clubs = (hand as i32) & 0x1FFF;
    let diamonds = ((hand >> 13) as i32) & 0x1FFF;
    let hearts = ((hand >> 26) as i32) & 0x1FFF;
    let spades = ((hand >> 39) as i32) & 0x1FFF;

    let rankmask = clubs | diamonds | hearts | spades;
    let irank = rankmask;

    let n_clubs = at!(t.n, clubs);
    let n_diamonds = at!(t.n, diamonds);
    let n_hearts = at!(t.n, hearts);
    let n_spades = at!(t.n, spades);

    if at!(t.n, irank) >= 5 {
        let mut sranks = 0;
        let mut suit_index = -1;
        if n_clubs >= 5 {
            suit_index = 0;
            sranks = clubs;
        } else if n_diamonds >= 5 {
            suit_index = 1;
            sranks = diamonds;
        } else if n_hearts >= 5 {
            suit_index = 2;
            sranks = hearts;
        } else if n_spades >= 5 {
            suit_index = 3;
            sranks = spades;
        }
        if suit_index >= 0 {
            let strval = at!(t.st, sranks);
            if strval > 0 {
                return (STRAIGHT_FLUSH << VSHIFT) ^ (strval << MAJOR_SHIFT);
            }
            return (FLUSH << VSHIFT) ^ at!(t.t5, sranks);
        }
        let strval = at!(t.st, rankmask);
        if strval > 0 {
            return (STRAIGHT << VSHIFT) ^ (strval << MAJOR_SHIFT);
        }
    }

    let ncards = n_clubs + n_diamonds + n_hearts + n_spades;
    let ndups = ncards - at!(t.n, irank);

    if ndups == 0 {
        (NO_PAIR << VSHIFT) ^ at!(t.t5, irank)
    } else if ndups == 1 {
        let two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        let topind = at!(t.tr, two_mask);
        let kickers = at!(t.t3, rankmask ^ (0x01 << topind));
        (ONE_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kickers
    } else if ndups == 2 {
        let two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        if two_mask > 0 {
            let topind = at!(t.tr, two_mask);
            let botind = at!(t.br, two_mask);
            let kicker = at!(t.tr, rankmask ^ two_mask);
            if kicker >= 0 {
                return (TWO_PAIR << VSHIFT)
                    ^ (topind << MAJOR_SHIFT)
                    ^ (botind << MINOR_SHIFT)
                    ^ (0x01 << kicker);
            }
            (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)
        } else {
            let three_mask =
                ((clubs & diamonds) | (hearts & spades)) & ((clubs & hearts) | (diamonds & spades));
            let topind = at!(t.tr, three_mask);
            let kickers = rankmask ^ (0x01 << topind);
            let mut kbits = 0;
            if kickers > 0 {
                kbits = 0x01 << at!(t.tr, kickers);
            }
            if kbits >= 0 && (kickers ^ kbits) > 0 {
                kbits ^= 0x01 << at!(t.tr, kickers ^ kbits);
            }
            (THREE_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ kbits
        }
    } else {
        let four_mask = clubs & diamonds & hearts & spades;
        if four_mask > 0 {
            let topind = at!(t.tr, four_mask);
            let kicker = at!(t.tr, rankmask ^ (0x01 << topind));
            if kicker >= 0 {
                return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (0x01 << kicker);
            }
            return (FOUR_OF_A_KIND << VSHIFT) ^ (topind << MAJOR_SHIFT);
        }

        let two_mask = rankmask ^ (clubs ^ diamonds ^ hearts ^ spades);
        if at!(t.n, two_mask) != ndups {
            let three_mask =
                ((clubs & diamonds) | (hearts & spades)) & ((clubs & hearts) | (diamonds & spades));
            let topind = at!(t.tr, three_mask);
            if two_mask > 0 {
                let botind = at!(t.tr, two_mask);
                return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
            }
            let botind = at!(t.tr, three_mask ^ (0x01 << topind));
            return (FULL_HOUSE << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT);
        }

        let topind = at!(t.tr, two_mask);
        let botind = at!(t.tr, two_mask ^ (0x01 << topind));
        let kicker = at!(t.tr, rankmask ^ (0x01 << topind) ^ (0x01 << botind));
        if kicker >= 0 {
            (TWO_PAIR << VSHIFT)
                ^ (topind << MAJOR_SHIFT)
                ^ (botind << MINOR_SHIFT)
                ^ (0x01 << kicker)
        } else {
            (TWO_PAIR << VSHIFT) ^ (topind << MAJOR_SHIFT) ^ (botind << MINOR_SHIFT)
        }
    }
}

// card / hand parsing
fn rank_of(c: u8) -> i32 {
    match c.to_ascii_uppercase() {
        b'2' => 0,
        b'3' => 1,
        b'4' => 2,
        b'5' => 3,
        b'6' => 4,
        b'7' => 5,
        b'8' => 6,
        b'9' => 7,
        b'T' => 8,
        b'J' => 9,
        b'Q' => 10,
        b'K' => 11,
        b'A' => 12,
        _ => -1,
    }
}

fn suit_of(c: u8) -> i32 {
    match c.to_ascii_lowercase() {
        b'c' => 0,
        b'd' => 1,
        b'h' => 2,
        b's' => 3,
        _ => -1,
    }
}

fn parse_cards(s: &str) -> Vec<u64> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len() / 2);
    let mut i = 0;
    while i + 1 < b.len() {
        let bit = 1u64 << (rank_of(b[i]) + suit_of(b[i + 1]) * RANK_COUNT);
        out.push(bit);
        i += 2;
    }
    out
}

const BOARD_TRIPLES: [[usize; 3]; 10] = [
    [0, 1, 2],
    [0, 1, 3],
    [0, 1, 4],
    [0, 2, 3],
    [0, 2, 4],
    [0, 3, 4],
    [1, 2, 3],
    [1, 2, 4],
    [1, 3, 4],
    [2, 3, 4],
];

fn hand_combos(cards: &[u64]) -> Vec<u64> {
    let mut out = Vec::with_capacity(cards.len() * cards.len() / 2);
    for i in 0..cards.len() {
        for j in (i + 1)..cards.len() {
            out.push(cards[i] | cards[j]);
        }
    }
    out
}

fn build_deck(known: u64) -> Vec<u64> {
    let mut deck = Vec::with_capacity(52);
    // Spades, Diamonds, Hearts, Clubs (matches Rust order)
    for &suit in &[3i32, 1, 2, 0] {
        for rank in 0..13 {
            let bit = 1u64 << (rank + suit * RANK_COUNT);
            if known & bit == 0 {
                deck.push(bit);
            }
        }
    }
    deck
}

fn eq_calc(t: &Tables, hands: &[Vec<u64>], board: &[u64]) -> Vec<f64> {
    let mut known = 0u64;
    let combos: Vec<Vec<u64>> = hands
        .iter()
        .map(|h| {
            for &b in h {
                known |= b;
            }
            hand_combos(h)
        })
        .collect();
    for &b in board {
        known |= b;
    }
    let deck = build_deck(known);

    let nhands = hands.len();
    let mut results = vec![0.0f64; nhands];
    let mut board_count = 0.0f64;
    let need = 5 - board.len();
    let dn = deck.len();

    let mut idx: Vec<usize> = (0..need).collect();
    let mut evals = vec![0i32; nhands];
    let mut encoded = [0u64; 5];
    encoded[..board.len()].copy_from_slice(board);

    let mut done = need > dn;
    while !done {
        for i in 0..need {
            encoded[board.len() + i] = deck[idx[i]];
        }

        let mut board_masks = [0u64; 10];
        for (i, triple) in BOARD_TRIPLES.iter().enumerate() {
            board_masks[i] = encoded[triple[0]] | encoded[triple[1]] | encoded[triple[2]];
        }

        let mut overall_max = 0;
        let mut shares = 0.0f64;
        let mut winner = 0;
        for h in 0..nhands {
            let mut best = 0;
            for &bm in &board_masks {
                for &combo in &combos[h] {
                    let v = evaluate_high(t, bm | combo);
                    if v > best {
                        best = v;
                    }
                }
            }
            evals[h] = best;
            if best > overall_max {
                overall_max = best;
                shares = 1.0;
                winner = h;
            } else if best == overall_max {
                shares += 1.0;
            }
        }

        if shares == 1.0 {
            results[winner] += 1.0;
        } else {
            for h in 0..nhands {
                if evals[h] == overall_max {
                    results[h] += 1.0 / shares;
                }
            }
        }
        board_count += 1.0;

        // advance odometer to the next combination, or stop
        let mut p = need as isize - 1;
        while p >= 0 && idx[p as usize] == dn - need + p as usize {
            p -= 1;
        }
        if p < 0 {
            done = true;
        } else {
            idx[p as usize] += 1;
            for i in (p as usize + 1)..need {
                idx[i] = idx[i - 1] + 1;
            }
        }
    }

    for r in &mut results {
        *r /= board_count;
    }
    results
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut board_str = String::new();
    if let Some(pos) = args.iter().position(|a| a == "--") {
        if pos + 1 < args.len() {
            board_str = args[pos + 1].clone();
        }
        args.truncate(pos);
    }
    if args.len() < 2 {
        eprintln!("usage: eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]");
        std::process::exit(1);
    }

    let tables = Tables::build();

    let hands: Vec<Vec<u64>> = args.iter().map(|a| parse_cards(a)).collect();
    let board = if board_str.is_empty() {
        Vec::new()
    } else {
        parse_cards(&board_str)
    };

    let results = eq_calc(&tables, &hands, &board);
    let parts: Vec<String> = results.iter().map(|r| format!("{:.16}", r)).collect();
    println!("{}", parts.join(" "));
}
