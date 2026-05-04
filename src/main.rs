use std::str::FromStr;

use crab_poker::{Board, OmahaHand, game::Hand};

pub fn main() {
    let board = Board::from_str("AdQhTd").unwrap();
    let hand = OmahaHand::from_str("AcAh3c3h").unwrap();
    println!("{:?}", hand.eval(&board));
}
