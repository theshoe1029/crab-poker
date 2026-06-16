use std::hash::Hash;

use crate::math::nCr;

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

pub struct Deck {
    pub cards: [Card; CARD_COUNT],
    pub pos: usize,
}

impl Deck {
    pub fn new(known: Vec<Card>) -> Deck {
        let known_mask: u64 = known.iter().fold(0u64, |acc, c| acc | c.encode());

        let mut cards = [EMPTY_CARD; 52];
        let mut pos = 0;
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
                    cards[pos] = Card { suit, rank };
                    pos += 1;
                }
            }
        }
        return Deck { cards, pos };
    }

    pub fn draw(&mut self) -> Card {
        let i = rand::random_range(0..self.pos);
        return self.remove(i);
    }

    pub fn remove(&mut self, idx: usize) -> Card {
        let card = self.cards[idx];
        for i in idx + 1..self.pos {
            self.cards[i - 1] = self.cards[i];
        }
        self.cards[idx] = EMPTY_CARD;
        self.pos -= 1;
        return card;
    }
}

#[derive(Debug)]
pub struct Hand {
    cards: Vec<Card>,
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

        Ok(Hand { cards: cards })
    }
}
