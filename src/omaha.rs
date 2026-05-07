use crate::game::{Board, Card, Hand, HandRank, HandType, Rank};
use itertools::Itertools;

#[derive(Debug)]
pub struct OmahaHand {
    cards: Vec<Card>,
}

impl std::str::FromStr for OmahaHand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cards: Vec<Card> = Vec::new();

        for i in 0..s.len() / 2 {
            let str_card = &s[2 * i..2 * i + 2];
            let card = Card::from_str(str_card)?;
            cards.push(card);
        }

        Ok(OmahaHand { cards: cards })
    }
}

impl Hand for OmahaHand {
    fn get_cards(&self) -> Vec<Card> {
        return self.cards.clone();
    }

    fn eval(&self, board: &Board) -> Result<HandRank, String> {
        match self
            .cards
            .iter()
            .combinations(2)
            .map(|combo| {
                if combo[0].rank == combo[1].rank {
                    eval_pair(combo[0].rank, board)
                } else {
                    eval_diff(combo[0], combo[1], board)
                }
            })
            .max()
        {
            Some(hand_rank) => Ok(hand_rank),
            None => Err("Could not determine hand rank".to_string()),
        }
    }
}

fn eval_pair(c: Rank, board: &Board) -> HandRank {
    let board_pair = highest_rank_with_count(2, board);

    if let Some(triple) = highest_rank_with_count(3, board) {
        return HandRank::new(HandType::FullHouse, vec![triple.max(c), triple.min(c)]); // if there is three of a kind on the board we have a full house
    }

    let Some(pair) = board_pair else {
        // if board is not paired we can't have a full house or two pair
        if board.card_count.get(&c).copied().unwrap_or(0) == 1 {
            return HandRank::new(HandType::ThreeOfAKind, vec![c]);
        }
        return HandRank::new(HandType::Pair, vec![c]);
    };

    if c == pair {
        return HandRank::new(HandType::FourOfAKind, vec![c]); // if board is paired with our pair we have quads
    }

    if board.card_count.get(&c).copied().unwrap_or(0) == 1 {
        return HandRank::new(HandType::FullHouse, vec![pair.max(c), pair.min(c)]);
    }
    // if we don't have a full house and there is a pair on the board we have 2 pair
    return HandRank::new(HandType::TwoPair, vec![pair.max(c), pair.min(c)]);
}

fn eval_diff(c1: &Card, c2: &Card, board: &Board) -> HandRank {
    let has_flush = c1.suit == c2.suit && board.suit_count[c1.suit as usize] >= 3;

    if has_flush {
        let suit = c1.suit;
        let board_suit_mask: u16 = board
            .cards
            .iter()
            .filter(|c| c.suit == suit)
            .fold(0u16, |m, c| m | (1u16 << c.rank as usize));
        let hole_mask: u16 = (1u16 << c1.rank as usize) | (1u16 << c2.rank as usize);
        if let Some(high) = get_straight(hole_mask, board_suit_mask) {
            return HandRank::new(HandType::StraightFlush, vec![high]);
        }
    }

    if let Some(triple) = highest_rank_with_count(3, board) {
        if triple == c1.rank {
            return HandRank::new(HandType::FourOfAKind, vec![c1.rank]);
        } else if triple == c2.rank {
            return HandRank::new(HandType::FourOfAKind, vec![c2.rank]);
        }
    }

    let c1_paired_on_board = board.card_count.get(&c1.rank) == Some(&2);
    let c1_on_board = board.card_count.get(&c1.rank) == Some(&1);
    let c2_paired_on_board = board.card_count.get(&c2.rank) == Some(&2);
    let c2_on_board = board.card_count.get(&c2.rank) == Some(&1);

    let c1_full = c1_paired_on_board && (c2_paired_on_board || c2_on_board);
    let c2_full = c2_paired_on_board && (c1_paired_on_board || c1_on_board);
    if c1_full && c2_full {
        // it's possible to have 2 pairs of the 2 cards in the combination on the board, so we need to take the higher one
        return HandRank::new(
            HandType::FullHouse,
            vec![c1.rank.max(c2.rank), c1.rank.min(c2.rank)],
        );
    } else if c1_full {
        return HandRank::new(HandType::FullHouse, vec![c1.rank, c2.rank]);
    } else if c2_full {
        return HandRank::new(HandType::FullHouse, vec![c2.rank, c1.rank]);
    }

    if has_flush {
        return HandRank::new(
            HandType::Flush,
            vec![c1.rank.max(c2.rank), c1.rank.min(c2.rank)],
        );
    }

    let hole_mask: u16 = (1u16 << c1.rank as usize) | (1u16 << c2.rank as usize);
    if let Some(high) = get_straight(hole_mask, board.rank_mask) {
        return HandRank::new(HandType::Straight, vec![high]);
    }

    if c1_paired_on_board {
        return HandRank::new(HandType::ThreeOfAKind, vec![c1.rank]);
    } else if c2_paired_on_board {
        return HandRank::new(HandType::ThreeOfAKind, vec![c2.rank]);
    }

    if c1_on_board && c2_on_board {
        return HandRank::new(
            HandType::TwoPair,
            vec![c1.rank.max(c2.rank), c1.rank.min(c2.rank)],
        );
    }

    if c1_on_board {
        return HandRank::new(HandType::Pair, vec![c1.rank]);
    } else if c2_on_board {
        return HandRank::new(HandType::Pair, vec![c2.rank]);
    }

    return HandRank::new(
        HandType::HighCard,
        vec![c1.rank.max(c2.rank), c1.rank.min(c2.rank)],
    );
}

fn highest_rank_with_count(n: u8, board: &Board) -> Option<Rank> {
    board
        .card_count
        .iter()
        .filter(|&(_k, v)| *v == n)
        .map(|(&k, _)| k)
        .max()
}

const STRAIGHTS: [u16; 10] = [
    0b1_0000_0000_1111, // wheel: A-2-3-4-5
    0b0_0000_0001_1111, // 2-3-4-5-6
    0b0_0000_0011_1110,
    0b0_0000_0111_1100,
    0b0_0000_1111_1000,
    0b0_0001_1111_0000,
    0b0_0011_1110_0000,
    0b0_0111_1100_0000,
    0b0_1111_1000_0000,
    0b1_1111_0000_0000, // T-J-Q-K-A
];

const STRAIGHT_HIGH_RANKS: [Rank; 10] = [
    Rank::Five,
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

fn get_straight(hole_mask: u16, board_mask: u16) -> Option<Rank> {
    STRAIGHTS.iter().enumerate().rev().find_map(|(i, &w)| {
        ((hole_mask | board_mask) & w == w
            && (hole_mask & w).count_ones() >= 2
            && (board_mask & w).count_ones() >= 3)
            .then_some(STRAIGHT_HIGH_RANKS[i])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn board(s: &str) -> Board {
        Board::from_str(s).unwrap()
    }

    fn card(s: &str) -> Card {
        Card::from_str(s).unwrap()
    }

    #[test]
    fn pair_when_board_has_no_pair() {
        // pocket AA, board has all distinct ranks → just our pair
        let b = board("2c3d4h5s7c");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::Pair, vec![Rank::Ace]),
        );
    }

    #[test]
    fn three_of_a_kind_when_board_has_no_pair() {
        // pocket AA, board has all distinct ranks
        let b = board("2c3d4h5sAc");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::ThreeOfAKind, vec![Rank::Ace]),
        );
    }

    #[test]
    fn four_of_a_kind_when_pocket_pair_matches_board_pair() {
        // pocket AA + AA on board → quad aces
        let b = board("AhAd2c3d4h");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::FourOfAKind, vec![Rank::Ace]),
        );
    }

    #[test]
    fn full_house_when_c_appears_once_on_board_alongside_a_pair() {
        // pocket AA, board has one A and a pair of K → aces full of kings
        let b = board("AhKcKd3s4h");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn full_house_orders_high_first_when_pocket_pair_is_lower() {
        // pocket 22, board has one 2 and a pair of K → kings full of twos
        let b = board("2hKcKd3s4h");
        assert_eq!(
            eval_pair(Rank::Two, &b),
            HandRank::new(HandType::FullHouse, vec![Rank::King, Rank::Two]),
        );
    }

    #[test]
    fn two_pair_when_board_pair_differs_and_c_not_on_board() {
        // pocket AA, board has KK and no aces → aces and kings
        let b = board("KcKd3s4h5c");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::TwoPair, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn two_pair_uses_highest_board_pair() {
        // pocket AA, board has both 22 and 33 → aces and threes (uses higher board pair)
        let b = board("2h2c3s3d4h");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::TwoPair, vec![Rank::Ace, Rank::Three]),
        );
    }

    #[test]
    fn full_house_when_pocket_pair_meets_board_trips() {
        // pocket AA, board has KKK → aces full of kings
        let b = board("KcKdKs3h4c");
        assert_eq!(
            eval_pair(Rank::Ace, &b),
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn straight_flush_uses_suited_hole_and_board() {
        // hole 9h Th + board JhQhKh → K-high straight flush
        let b = board("JhQhKh2c3d");
        assert_eq!(
            eval_diff(&card("9h"), &card("Th"), &b),
            HandRank::new(HandType::StraightFlush, vec![Rank::King]),
        );
    }

    #[test]
    fn four_of_a_kind_when_board_trips_match_hole() {
        // hole As Kh + board AhAdAc → quad aces
        let b = board("AhAdAc2c3d");
        assert_eq!(
            eval_diff(&card("As"), &card("Kh"), &b),
            HandRank::new(HandType::FourOfAKind, vec![Rank::Ace]),
        );
    }

    #[test]
    fn full_house_when_both_hole_cards_paired_on_board() {
        // hole Ah Kc + board As Ac Ks Kd → aces full of kings (use higher pair as trips)
        let b = board("AsAcKsKd2c");
        assert_eq!(
            eval_diff(&card("Ah"), &card("Kc"), &b),
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn full_house_when_c1_pairs_board_and_c2_appears_once() {
        // hole Ah Kc + board Ac Ad Ks 2c 3d → aces full of kings
        let b = board("AcAdKs2c3d");
        assert_eq!(
            eval_diff(&card("Ah"), &card("Kc"), &b),
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn full_house_when_c2_pairs_board_and_c1_appears_once() {
        // hole Kc Ah + board Ac Ad Ks 2c 3d → aces full of kings (c2 is the trips)
        let b = board("AcAdKs2c3d");
        assert_eq!(
            eval_diff(&card("Kc"), &card("Ah"), &b),
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn flush_when_no_straight() {
        // hole Ah Kh + board 2h 5h 9h → ace-high flush
        let b = board("2h5h9hTcJs");
        assert_eq!(
            eval_diff(&card("Ah"), &card("Kh"), &b),
            HandRank::new(HandType::Flush, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn straight_when_unsuited() {
        // hole 9c Td + board JcQdKh → K-high straight, no flush
        let b = board("JcQdKh2s3d");
        assert_eq!(
            eval_diff(&card("9c"), &card("Td"), &b),
            HandRank::new(HandType::Straight, vec![Rank::King]),
        );
    }

    #[test]
    fn three_of_a_kind_when_c1_pairs_board() {
        // hole Ah 7c + board Ac Ad → trip aces
        let b = board("AcAd2s3d4h");
        assert_eq!(
            eval_diff(&card("Ah"), &card("7c"), &b),
            HandRank::new(HandType::ThreeOfAKind, vec![Rank::Ace]),
        );
    }

    #[test]
    fn three_of_a_kind_when_c2_pairs_board() {
        // hole 7c Ah + board Ac Ad → trip aces (via c2)
        let b = board("AcAd2s3d4h");
        assert_eq!(
            eval_diff(&card("7c"), &card("Ah"), &b),
            HandRank::new(HandType::ThreeOfAKind, vec![Rank::Ace]),
        );
    }

    #[test]
    fn two_pair_when_both_hole_cards_appear_on_board() {
        // hole Ah Kc + board As Kd 2s 3h 4c → aces and kings
        let b = board("AsKd2s3h4c");
        assert_eq!(
            eval_diff(&card("Ah"), &card("Kc"), &b),
            HandRank::new(HandType::TwoPair, vec![Rank::Ace, Rank::King]),
        );
    }

    #[test]
    fn pair_when_only_c1_appears_on_board() {
        // hole Ah 7c + board As 3d 4h 5s 9d → pair of aces
        let b = board("As3d4h5s9d");
        assert_eq!(
            eval_diff(&card("Ah"), &card("7c"), &b),
            HandRank::new(HandType::Pair, vec![Rank::Ace]),
        );
    }

    #[test]
    fn pair_when_only_c2_appears_on_board() {
        // hole 7c Ah + board As 3d 4h 5s 9d → pair of aces (via c2)
        let b = board("As3d4h5s9d");
        assert_eq!(
            eval_diff(&card("7c"), &card("Ah"), &b),
            HandRank::new(HandType::Pair, vec![Rank::Ace]),
        );
    }

    #[test]
    fn high_card_when_neither_hole_matches_board() {
        // hole Ah Kc + board 2c 3d 4h 6s 8d → AK high
        let b = board("2c3d4h6s8d");
        assert_eq!(
            eval_diff(&card("Ah"), &card("Kc"), &b),
            HandRank::new(HandType::HighCard, vec![Rank::Ace, Rank::King]),
        );
    }

    fn hand(s: &str) -> OmahaHand {
        OmahaHand::from_str(s).unwrap()
    }

    #[test]
    fn aces_two_pair_beats_queens_two_pair_on_paired_king_board() {
        // board pairs the K; both players make two pair, AcAs > QcQd
        let b = board("KhKs5c3d2h");
        let aces = hand("AcAsJhTd").eval(&b).unwrap();
        let queens = hand("QcQd7s8c").eval(&b).unwrap();
        assert_eq!(
            aces,
            HandRank::new(HandType::TwoPair, vec![Rank::Ace, Rank::King])
        );
        assert_eq!(
            queens,
            HandRank::new(HandType::TwoPair, vec![Rank::King, Rank::Queen])
        );
        assert!(aces > queens);
    }

    #[test]
    fn full_house_beats_two_pair_on_same_board() {
        // pocket 55 + board KK5 → kings full of fives, beats AA two pair
        let b = board("KhKs5c3d2h");
        let boat = hand("5h5d7s8c").eval(&b).unwrap();
        let two_pair = hand("AcAsJhTd").eval(&b).unwrap();
        assert_eq!(
            boat,
            HandRank::new(HandType::FullHouse, vec![Rank::King, Rank::Five])
        );
        assert!(boat > two_pair);
    }

    #[test]
    fn straight_flush_beats_flush_on_three_heart_board() {
        // board JhQhKh + Ah Th in hand → A-high straight flush vs A-high flush
        let b = board("JhQhKh5c2d");
        let sf = hand("ThAh4d6s").eval(&b).unwrap();
        let flush = hand("Ah9h4d6s").eval(&b).unwrap();
        assert_eq!(sf, HandRank::new(HandType::StraightFlush, vec![Rank::Ace]));
        assert_eq!(
            flush,
            HandRank::new(HandType::Flush, vec![Rank::Ace, Rank::Nine])
        );
        assert!(sf > flush);
    }

    #[test]
    fn quads_beat_full_house_on_trip_king_board() {
        // board KKK; one player has the case K → quads, other has AA → aces full
        let b = board("KhKsKc5d2h");
        let quads = hand("KdAcJhTd").eval(&b).unwrap();
        let boat = hand("AcAdJhTd").eval(&b).unwrap();
        assert_eq!(
            quads,
            HandRank::new(HandType::FourOfAKind, vec![Rank::King])
        );
        assert_eq!(
            boat,
            HandRank::new(HandType::FullHouse, vec![Rank::Ace, Rank::King])
        );
        assert!(quads > boat);
    }
}
