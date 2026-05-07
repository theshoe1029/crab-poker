use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

use crate::OmahaHand;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Card {
    pub(crate) rank: Rank,
    pub(crate) suit: Suit,
}

impl std::str::FromStr for Card {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        let rank_char = chars.next().ok_or_else(|| format!("empty card string"))?;
        let suit_char = chars
            .next()
            .ok_or_else(|| format!("missing suit in '{s}'"))?;
        if s.len() > 2 {
            return Err(format!("card string '{s}' too long"));
        }

        let rank = match rank_char {
            '2' => Rank::Two,
            '3' => Rank::Three,
            '4' => Rank::Four,
            '5' => Rank::Five,
            '6' => Rank::Six,
            '7' => Rank::Seven,
            '8' => Rank::Eight,
            '9' => Rank::Nine,
            'T' | 't' => Rank::Ten,
            'J' | 'j' => Rank::Jack,
            'Q' | 'q' => Rank::Queen,
            'K' | 'k' => Rank::King,
            'A' | 'a' => Rank::Ace,
            other => return Err(format!("invalid rank '{other}'")),
        };

        let suit = match suit_char {
            'c' | 'C' => Suit::Clubs,
            'd' | 'D' => Suit::Diamonds,
            'h' | 'H' => Suit::Hearts,
            's' | 'S' => Suit::Spades,
            other => return Err(format!("invalid suit '{other}'")),
        };

        Ok(Card { rank, suit })
    }
}

#[derive(Debug)]
pub struct Board {
    pub(crate) cards: Vec<Card>,
    pub(crate) card_count: HashMap<Rank, u8>,
    pub(crate) rank_mask: u16,
    pub(crate) suit_count: [u8; 4],
}

impl std::str::FromStr for Board {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cards: Vec<Card> = Vec::new();
        let mut suit_count = [0; 4];
        let mut card_count = HashMap::new();
        let mut rank_mask: u16 = 0;

        for i in 0..s.len() / 2 {
            let str_card = &s[2 * i..2 * i + 2];
            let card = Card::from_str(str_card)?;
            let suit = card.suit as usize;
            let rank = card.rank as usize;

            cards.push(card);
            let count = card_count.entry(card.rank).or_insert(0);
            *count += 1;
            rank_mask |= 1 << rank;
            suit_count[suit] += 1;
        }

        Ok(Board {
            cards: cards,
            suit_count: suit_count,
            card_count: card_count,
            rank_mask: rank_mask,
        })
    }
}

impl Board {
    pub fn get_combinations(&self, deck: &Vec<Card>) -> Vec<Board> {
        let cards_left = 5 - self.cards.len();
        return deck
            .iter()
            .combinations(cards_left)
            .map(|c| self.update_board(c))
            .collect();
    }

    pub fn update_board(&self, cards: Vec<&Card>) -> Board {
        let mut new_cards = self.cards.clone();
        let mut new_suit_count = self.suit_count.clone();
        let mut new_card_count = self.card_count.clone();
        let mut new_rank_mask = self.rank_mask;

        for c in cards {
            let card = c.clone();
            let suit = card.suit as usize;
            let rank = card.rank as usize;

            new_cards.push(card);
            let count = new_card_count.entry(card.rank).or_insert(0);
            *count += 1;
            new_rank_mask |= 1 << rank;
            new_suit_count[suit] += 1;
        }

        Board {
            cards: new_cards,
            suit_count: new_suit_count,
            card_count: new_card_count,
            rank_mask: new_rank_mask,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum HandType {
    HighCard,
    Pair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

#[derive(Debug, PartialEq, Eq)]
pub struct HandRank {
    pub(crate) hand_type: HandType,
    pub(crate) tie_break: Vec<Rank>,
}

impl HandRank {
    pub fn new(hand_type: HandType, tie_break: Vec<Rank>) -> Self {
        HandRank {
            hand_type,
            tie_break,
        }
    }
}

impl Ord for HandRank {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.hand_type
            .cmp(&other.hand_type)
            .then_with(|| self.tie_break.cmp(&other.tie_break))
    }
}

impl PartialOrd for HandRank {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub trait Hand {
    fn get_cards(&self) -> Vec<Card>;
    fn eval(&self, board: &Board) -> Result<HandRank, String>;
}

#[derive(Debug)]
pub struct Game<T: Hand> {
    players: Vec<T>,
    board: Board,
    deck: Vec<Card>,
}

impl Game<OmahaHand> {
    pub fn new(players: Vec<OmahaHand>, board: Board) -> Self {
        let player_cards: Vec<Card> = players.iter().flat_map(|oh| oh.get_cards()).collect();
        let mut deck: Vec<Card> = Vec::new();

        for suit in vec![Suit::Spades, Suit::Diamonds, Suit::Hearts, Suit::Clubs] {
            for rank in vec![
                Rank::Two,
                Rank::Three,
                Rank::Four,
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
            ] {
                let card = Card { suit, rank };
                if !player_cards.contains(&card) && !board.cards.contains(&card) {
                    deck.push(card);
                }
            }
        }
        Game {
            players,
            board,
            deck,
        }
    }

    pub fn eq_calc(&self) -> Vec<f64> {
        let mut eq: Vec<f64> = Vec::new();
        for _i in 0..self.players.len() {
            eq.push(0.0);
        }

        let combos = self.board.get_combinations(&self.deck);
        let n_combos = combos.len() as f64;
        for board in combos {
            if let Some(i_win) = self.players.iter().map(|h| h.eval(&board)).position_max() {
                eq[i_win] += 1.0;
            }
        }
        return eq.iter().map(|v| v / n_combos).collect();
    }
}
