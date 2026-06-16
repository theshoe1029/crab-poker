use std::{cmp::max, str::FromStr};

use crab_poker::{
    // Board, OmahaHand,
    evaluate::evaluate_high,
    game::{Card, Deck, Rank},
};
use itertools::Itertools;
use rand::seq::IteratorRandom;

fn from_str(s: &str) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();

    for i in 0..s.len() / 2 {
        let str_card = &s[2 * i..2 * i + 2];
        match Card::from_str(str_card) {
            Ok(c) => cards.push(c),
            Err(e) => panic!("{}", e),
        }
    }

    return cards;
}

pub fn main() {
    // let h1 = OmahaHand::from_str("AhAcTh9c3d").unwrap();
    // let h2 = OmahaHand::from_str("KdQcTdJh8h").unwrap();
    // let game: Game<OmahaHand> = Game::new(vec![h1, h2], Board::from_str("9h8dKc").unwrap());
    // println!("{:?}", game.eq_calc());
    let p1_masks: Vec<u64> = from_str("AhKdQcJdTh")
        .iter()
        .combinations(2)
        .map(|v| v.iter().fold(0u64, |acc, c| acc | c.encode()))
        .collect();
    let p2_masks: Vec<u64> = from_str("KhKcKs9c3d")
        .iter()
        .combinations(2)
        .map(|v| v.iter().fold(0u64, |acc, c| acc | c.encode()))
        .collect();
    let deck = Deck::new([from_str("AhKdQcJdTh"), from_str("KhKcKs9c3d")].concat());

    let mut win1 = 0f64;
    let mut win2 = 0f64;
    let mut nboards = 0f64;
    for board in deck.cards[..deck.pos].iter().combinations(5) {
        let board_masks: Vec<u64> = board
            .iter()
            .combinations(3)
            .map(|b| b.iter().fold(0u64, |acc, c| acc | c.encode()))
            .collect();

        let mut p1_max = -1;
        let mut p2_max = -1;
        for mask in board_masks {
            p1_max = max(
                p1_max,
                p1_masks
                    .iter()
                    .map(|hand| evaluate_high(mask | hand))
                    .max()
                    .unwrap(),
            );
            p2_max = max(
                p2_max,
                p2_masks
                    .iter()
                    .map(|hand| evaluate_high(mask | hand))
                    .max()
                    .unwrap(),
            );
        }

        if p1_max > p2_max {
            win1 += 1f64;
        } else if p2_max > p1_max {
            win2 += 1f64;
        } else {
            win1 += 0.5;
            win2 += 0.5;
        }

        nboards += 1f64;
    }

    println!("{:} {:}", win1 / nboards, win2 / nboards);
}
