use std::str::FromStr;

use crab_poker::{Board, OmahaHand, game::Game};

pub fn main() {
    let h1 = OmahaHand::from_str("AhAcTh9c3d").unwrap();
    let h2 = OmahaHand::from_str("KdQcTdJh8h").unwrap();
    let game: Game<OmahaHand> = Game::new(vec![h1, h2], Board::from_str("9h8dKc").unwrap());
    println!("{:?}", game.eq_calc());
}
