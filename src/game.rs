use std::hash::Hash;

use crate::evaluate::evaluate_high;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Suit {
    Empty = -1,
    Clubs = 0,
    Diamonds = 1,
    Hearts = 2,
    Spades = 3,
}
pub const SUIT_COUNT: u16 = 4;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Rank {
    Empty = -1,
    Two = 0,
    Three = 1,
    Four = 2,
    Five = 3,
    Six = 4,
    Seven = 5,
    Eight = 6,
    Nine = 7,
    Ten = 8,
    Jack = 9,
    Queen = 10,
    King = 11,
    Ace = 12,
}
pub const RANK_COUNT: u16 = 13;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}
pub const CARD_COUNT: usize = 52;
pub const EMPTY_CARD: Card = Card {
    suit: Suit::Empty,
    rank: Rank::Empty,
};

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

impl Card {
    pub fn encode(&self) -> u64 {
        1 << ((self.rank as i32) + (self.suit as i32) * (RANK_COUNT as i32))
    }
}

pub fn encode_cards(cards: Vec<&Card>) -> u64 {
    return cards.iter().fold(0u64, |acc, c| acc | c.encode());
}

pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new(known: Vec<Card>) -> Self {
        let known_mask: u64 = known.iter().fold(0u64, |acc, c| acc | c.encode());

        let mut cards = Vec::with_capacity(52 - known.len());
        for suit in [Suit::Spades, Suit::Diamonds, Suit::Hearts, Suit::Clubs] {
            for rank in [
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
                if known_mask & card.encode() == 0 {
                    cards.push(Card { suit, rank });
                }
            }
        }
        return Deck { cards };
    }
}

#[derive(Debug, Clone)]
pub struct Hand {
    pub cards: Vec<Card>,
    pub combos: Vec<u64>,
}

impl std::str::FromStr for Hand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cards: Vec<Card> = Vec::new();

        for i in 0..s.len() / 2 {
            let str_card = &s[2 * i..2 * i + 2];
            match Card::from_str(str_card) {
                Ok(card) => cards.push(card),
                Err(e) => return Err(e),
            }
        }

        let mut combos = Vec::with_capacity(cards.len() * cards.len() / 2);
        for i in 0..cards.len() {
            for j in (i + 1)..cards.len() {
                combos.push(cards[i].encode() | cards[j].encode());
            }
        }

        Ok(Hand { cards, combos })
    }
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

pub struct Game {
    hands: Vec<Hand>,
    deck: Deck,
    board_count: usize,
}

impl Game {
    pub fn new(hands: Vec<Hand>, board: Vec<Card>) -> Self {
        let known_cards: Vec<Card> = hands.iter().map(|h| h.cards.clone()).flatten().collect();
        let board_count = board.len();
        let deck = Deck::new(known_cards.into_iter().chain(board).collect());
        return Game {
            hands,
            deck,
            board_count,
        };
    }

    pub fn eq_calc(&self) -> Vec<f64> {
        let mut results = vec![0.0; self.hands.len()];
        let mut board_count: f64 = 0.0;

        // Pre-encode the deck once so the hot loop only does index lookups.
        let deck: Vec<u64> = self.deck.cards.iter().map(|c| c.encode()).collect();
        let n = deck.len();
        let k = 5 - self.board_count;

        // Reused across board iterations to avoid per-board heap allocation.
        let mut evals = vec![0; self.hands.len()];

        // Allocation-free iteration over every k-card combination of deck
        // indices (odometer), replacing itertools' allocating `combinations`.
        let mut idx: Vec<usize> = (0..k).collect();
        loop {
            let mut encoded = [0u64; 5];
            for i in 0..k {
                encoded[i] = deck[idx[i]];
            }
            let mut board_masks = [0u64; 10];
            for (i, triple) in BOARD_TRIPLES.iter().enumerate() {
                board_masks[i] = encoded[triple[0]] | encoded[triple[1]] | encoded[triple[2]];
            }

            let mut overall_max = 0;
            let mut shares = 0.0;
            let mut winner = 0;
            for i in 0..self.hands.len() {
                let mut best = 0;
                for &board_mask in &board_masks {
                    for &combo in &self.hands[i].combos {
                        best = best.max(evaluate_high(board_mask | combo));
                    }
                }
                evals[i] = best;

                if best > overall_max {
                    overall_max = best;
                    shares = 1.0;
                    winner = i;
                } else if best == overall_max {
                    shares += 1.0;
                }
            }

            if shares == 1.0 {
                results[winner] += 1.0;
            } else {
                for i in 0..evals.len() {
                    if evals[i] == overall_max {
                        results[i] += 1.0 / shares;
                    }
                }
            }

            board_count += 1.0;

            // Advance the odometer to the next combination, or stop.
            if k == 0 {
                break;
            }
            let mut p = k - 1;
            while idx[p] == n - k + p {
                if p == 0 {
                    return results.iter().map(|s| s / board_count).collect();
                }
                p -= 1;
            }
            idx[p] += 1;
            for i in (p + 1)..k {
                idx[i] = idx[i - 1] + 1;
            }
        }

        return results.iter().map(|s| s / board_count).collect();
    }
}
