//! The `cliq._native` extension module: thin wrappers over `cliq::api`. The Python API that
//! users see lives in `cliq/__init__.py`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

type Terms = Vec<(String, f64, f64)>;
type Expect = (f64, Terms);

fn err(e: String) -> PyErr {
    PyValueError::new_err(e)
}

fn expect_tuple(e: cliq::api::Expectation) -> Expect {
    (
        e.value,
        e.terms
            .into_iter()
            .map(|t| (t.pauli, t.coeff, t.value))
            .collect(),
    )
}

/// simulate(src, seed, shots, expect, q0_right) -> (qubits, seed, statevector, measured,
/// samples, expectations, warnings)
#[pyfunction]
#[pyo3(signature = (src, seed, shots=None, expect=Vec::new(), q0_right=false))]
#[allow(clippy::type_complexity)]
fn simulate(
    py: Python<'_>,
    src: &str,
    seed: u64,
    shots: Option<usize>,
    expect: Vec<String>,
    q0_right: bool,
) -> PyResult<(
    usize,
    u64,
    Vec<(f64, f64)>,
    Vec<(usize, u8)>,
    Option<Vec<usize>>,
    Vec<Expect>,
    Vec<String>,
)> {
    let src = src.to_owned();
    let r = py
        .detach(move || cliq::api::simulate(&src, seed, shots, &expect, q0_right))
        .map_err(err)?;
    Ok((
        r.qubits,
        r.seed,
        r.statevector,
        r.measured,
        r.samples,
        r.expectations.into_iter().map(expect_tuple).collect(),
        r.warnings,
    ))
}

/// expectation(observable, statevector, q0_right) -> (value, [(pauli, coeff, value)])
#[pyfunction]
#[pyo3(signature = (observable, statevector, q0_right=false))]
fn expectation(observable: &str, statevector: Vec<(f64, f64)>, q0_right: bool) -> PyResult<Expect> {
    cliq::api::expectation(observable, &statevector, q0_right)
        .map(expect_tuple)
        .map_err(err)
}

#[pyfunction]
fn qubits(src: &str) -> PyResult<usize> {
    cliq::api::qubits(src).map_err(err)
}

#[pyfunction]
fn default_seed() -> u64 {
    cliq::api::default_seed()
}

#[pyfunction]
fn qasm_to_cliq(text: &str) -> PyResult<String> {
    cliq::api::qasm_to_cliq(text).map_err(err)
}

#[pyfunction]
#[pyo3(signature = (src, v3=true))]
fn cliq_to_qasm(src: &str, v3: bool) -> PyResult<(String, Vec<String>)> {
    cliq::api::cliq_to_qasm(src, v3).map_err(err)
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", cliq::api::version())?;
    m.add_function(wrap_pyfunction!(simulate, m)?)?;
    m.add_function(wrap_pyfunction!(expectation, m)?)?;
    m.add_function(wrap_pyfunction!(qubits, m)?)?;
    m.add_function(wrap_pyfunction!(default_seed, m)?)?;
    m.add_function(wrap_pyfunction!(qasm_to_cliq, m)?)?;
    m.add_function(wrap_pyfunction!(cliq_to_qasm, m)?)?;
    Ok(())
}
