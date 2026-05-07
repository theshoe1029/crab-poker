use crate::game::{Board, Hand, HandRank};
use crate::omaha::OmahaHand;
use pyo3::basic::CompareOp;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::str::FromStr;

#[pyclass(name = "Board", module = "crab_poker")]
pub struct PyBoard {
    pub(crate) inner: Board,
}

#[pymethods]
impl PyBoard {
    #[new]
    fn new(s: &str) -> PyResult<Self> {
        Board::from_str(s)
            .map(|inner| PyBoard { inner })
            .map_err(PyValueError::new_err)
    }
}

#[pyclass(name = "OmahaHand", module = "crab_poker")]
pub struct PyOmahaHand {
    pub(crate) inner: OmahaHand,
}

#[pymethods]
impl PyOmahaHand {
    #[new]
    fn new(s: &str) -> PyResult<Self> {
        OmahaHand::from_str(s)
            .map(|inner| PyOmahaHand { inner })
            .map_err(PyValueError::new_err)
    }

    fn eval(&self, board: &PyBoard) -> PyResult<PyHandRank> {
        self.inner
            .eval(&board.inner)
            .map(|inner| PyHandRank { inner })
            .map_err(PyValueError::new_err)
    }
}

#[pyclass(name = "HandRank", module = "crab_poker")]
pub struct PyHandRank {
    pub(crate) inner: HandRank,
}

#[pymethods]
impl PyHandRank {
    #[getter]
    fn hand_type(&self) -> String {
        format!("{:?}", self.inner.hand_type)
    }

    #[getter]
    fn tie_break(&self) -> Vec<String> {
        self.inner
            .tie_break
            .iter()
            .map(|r| format!("{:?}", r))
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "HandRank({:?}, {:?})",
            self.inner.hand_type, self.inner.tie_break
        )
    }

    fn __richcmp__(&self, other: &PyHandRank, op: CompareOp) -> bool {
        op.matches(self.inner.cmp(&other.inner))
    }
}

#[pymodule]
fn crab_poker(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyBoard>()?;
    m.add_class::<PyOmahaHand>()?;
    m.add_class::<PyHandRank>()?;
    Ok(())
}
