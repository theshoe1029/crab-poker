use crate::game::{Card, Game, Hand};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::str::FromStr;

fn parse_board(s: &str) -> Result<Vec<Card>, String> {
    if s.is_empty() {
        return Ok(vec![]);
    }
    if s.len() % 2 != 0 {
        return Err(format!("invalid board string '{s}'"));
    }

    let mut cards = Vec::with_capacity(s.len() / 2);
    for i in 0..s.len() / 2 {
        let str_card = &s[2 * i..2 * i + 2];
        cards.push(Card::from_str(str_card)?);
    }
    Ok(cards)
}

fn parse_hands(hands: Vec<Bound<'_, PyAny>>) -> PyResult<Vec<Hand>> {
    hands
        .iter()
        .map(|hand| {
            if let Ok(py_hand) = hand.extract::<PyRef<PyHand>>() {
                Ok(py_hand.inner.clone())
            } else if let Ok(s) = hand.extract::<String>() {
                Hand::from_str(&s).map_err(PyValueError::new_err)
            } else {
                Err(PyValueError::new_err(
                    "hands must be strings or Hand objects",
                ))
            }
        })
        .collect()
}

#[pyclass(name = "Hand", module = "crab_poker")]
pub struct PyHand {
    pub(crate) inner: Hand,
}

#[pymethods]
impl PyHand {
    #[new]
    fn new(s: &str) -> PyResult<Self> {
        Hand::from_str(s)
            .map(|inner| PyHand { inner })
            .map_err(PyValueError::new_err)
    }
}

#[pyclass(name = "Game", module = "crab_poker")]
pub struct PyGame {
    pub(crate) inner: Game,
}

#[pymethods]
impl PyGame {
    #[new]
    #[pyo3(signature = (hands, board=""))]
    fn new(hands: Vec<Bound<'_, PyAny>>, board: &str) -> PyResult<Self> {
        let rust_hands = parse_hands(hands)?;
        let board_cards = parse_board(board).map_err(PyValueError::new_err)?;

        Ok(PyGame {
            inner: Game::new(rust_hands, board_cards),
        })
    }

    fn eq_calc(&self) -> Vec<f64> {
        self.inner.eq_calc()
    }
}

#[pymodule]
fn crab_poker(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyHand>()?;
    m.add_class::<PyGame>()?;
    Ok(())
}
