//! Keep Python objects outside numerical loops. Data crosses the boundary once per job.
use crate::{Device, batch, eqe, simulate};
use pyo3::{exceptions::PyValueError, prelude::*};
use serde::Serialize;

fn encode<T: Serialize>(out: Result<T, String>) -> PyResult<String> {
    serde_json::to_string(&out.map_err(PyValueError::new_err)?)
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn validate(text: &str) -> PyResult<String> {
    encode(Device::parse(text))
}

#[pyfunction]
fn run(py: Python<'_>, text: String, index: usize) -> PyResult<String> {
    py.detach(|| encode(Device::parse(&text).and_then(|d| simulate(&d, index))))
}

#[pyfunction]
fn response(py: Python<'_>, text: String, probe: f64) -> PyResult<String> {
    py.detach(|| encode(Device::parse(&text).and_then(|d| eqe(&d, probe))))
}

#[pyfunction]
fn many(py: Python<'_>, items: Vec<String>, threads: usize) -> PyResult<String> {
    py.detach(|| {
        let cases = items
            .iter()
            .map(|t| Device::parse(t))
            .collect::<Result<Vec<_>, _>>();
        encode(cases.and_then(|ds| batch(&ds, threads)))
    })
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(validate, module)?)?;
    module.add_function(wrap_pyfunction!(run, module)?)?;
    module.add_function(wrap_pyfunction!(response, module)?)?;
    module.add_function(wrap_pyfunction!(many, module)?)?;
    Ok(())
}
