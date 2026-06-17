use std::str::FromStr;

use crab_poker::game::{Game, Hand};

pub fn main() {
    let h1 = Hand::from_str("AhKdQcJdTh").unwrap();
    let h2 = Hand::from_str("KhKcKs9c3d").unwrap();
    let game = Game::new(vec![h1, h2], vec![]);
    println!("{:?}", game.eq_calc());
    // 0.5737937714831168 0.4262062285168832
}
