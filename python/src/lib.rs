//! The `cliq._native` extension module: thin wrappers over `cliq::api`. The Python API that
//! users see lives in `cliq/__init__.py`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

type Terms = Vec<(String, f64, f64)>;
type Expect = (f64, Terms);

fn err(e: String) -> PyErr {
    PyValueError::new_err(e)
}

/// Every `src` below is CLIQ text, or an OpenQASM program with `qasm=True`.
fn program(text: &str, qasm: bool) -> cliq::api::Program<'_> {
    cliq::api::Program { text, qasm }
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

/// Runs `call` with `path` as the file the text came from, if it came from one, so that a
/// `CHIP file` or `NOISE FROM` line is looked up beside it. The folder is set for this thread only.
fn beside<T>(path: Option<&str>, call: impl FnOnce() -> T) -> T {
    match path {
        Some(p) => cliq::api::in_folder_of(p, call),
        None => call(),
    }
}

/// The `chip=`, `map=` and `minimize=` of a run under `NOISE SWAP` or `LINK`, its `noise=` file
/// and `legacy_seed=`.
fn placement(
    chip: Option<String>,
    map: Option<String>,
    minimize: &str,
    noise: Option<String>,
    legacy_seed: bool,
) -> PyResult<cliq::api::Placement> {
    let minimize = cliq::api::Minimize::parse(minimize).map_err(err)?;
    Ok(cliq::api::Placement {
        chip,
        map,
        minimize,
        noise,
        dir: None,
        legacy_seed,
    })
}

/// simulate(src, seed, shots, expect, q0_right, qasm, chip, map, minimize) -> (qubits, seed, statevector, measured,
/// samples, registers, records, expectations, warnings)
#[pyfunction]
#[pyo3(signature = (src, seed, shots=None, expect=Vec::new(), q0_right=false, qasm=false,
                    chip=None, map=None, minimize="swaps",
                    noise=None, legacy_seed=false, path=None))]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn simulate(
    py: Python<'_>,
    src: &str,
    seed: u64,
    shots: Option<usize>,
    expect: Vec<String>,
    q0_right: bool,
    qasm: bool,
    chip: Option<String>,
    map: Option<String>,
    minimize: &str,
    noise: Option<String>,
    legacy_seed: bool,
    path: Option<String>,
) -> PyResult<(
    usize,
    u64,
    Vec<(f64, f64)>,
    Vec<(usize, u8)>,
    Option<Vec<usize>>,
    Vec<(String, usize)>,
    Vec<String>,
    Vec<Expect>,
    Vec<String>,
)> {
    let src = src.to_owned();
    let on = placement(chip, map, minimize, noise, legacy_seed)?;
    let r = py
        .detach(move || {
            beside(path.as_deref(), || {
                cliq::api::simulate_on(program(&src, qasm), seed, shots, &expect, q0_right, &on)
            })
        })
        .map_err(err)?;
    Ok((
        r.qubits,
        r.seed,
        r.statevector,
        r.measured,
        r.samples,
        r.registers,
        r.records,
        r.expectations.into_iter().map(expect_tuple).collect(),
        r.warnings,
    ))
}

/// noise_report(src, seed, shots, q0_right, qasm, chip, map, minimize, noise, legacy_seed, path)
/// -> (the JSON of `cliq noise --json`, warnings)
#[pyfunction]
#[pyo3(signature = (src, seed, shots, q0_right, qasm, chip, map, minimize, noise, legacy_seed,
                    path=None))]
#[allow(clippy::too_many_arguments)]
fn noise_report(
    py: Python<'_>,
    src: &str,
    seed: u64,
    shots: Option<usize>,
    q0_right: bool,
    qasm: bool,
    chip: Option<String>,
    map: Option<String>,
    minimize: &str,
    noise: Option<String>,
    legacy_seed: bool,
    path: Option<String>,
) -> PyResult<(String, Vec<String>)> {
    let src = src.to_owned();
    let on = placement(chip, map, minimize, noise, legacy_seed)?;
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::noise_report(program(&src, qasm), seed, shots, q0_right, &on)
        })
    })
    .map_err(err)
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
#[pyo3(signature = (src, qasm=false, path=None))]
fn qubits(src: &str, qasm: bool, path: Option<&str>) -> PyResult<usize> {
    beside(path, || cliq::api::qubits(program(src, qasm))).map_err(err)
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
#[pyo3(signature = (src, v3=true, qasm=false, path=None))]
fn cliq_to_qasm(
    src: &str,
    v3: bool,
    qasm: bool,
    path: Option<&str>,
) -> PyResult<(String, Vec<String>)> {
    beside(path, || cliq::api::cliq_to_qasm(program(src, qasm), v3)).map_err(err)
}

/// mapping_json(src, chip, map, qasm, minimize, compare): the document `cliq map --json` prints.
#[pyfunction]
#[pyo3(signature = (src, chip=None, map=None, qasm=false, minimize="swaps", compare=false, path=None))]
#[allow(clippy::too_many_arguments)]
fn mapping_json(
    py: Python<'_>,
    src: &str,
    chip: Option<String>,
    map: Option<String>,
    qasm: bool,
    minimize: &str,
    compare: bool,
    path: Option<String>,
) -> PyResult<String> {
    let src = src.to_owned();
    let minimize = cliq::api::Minimize::parse(minimize).map_err(err)?;
    let options = cliq::api::MapOptions { minimize, compare };
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::mapping_with(
                program(&src, qasm),
                chip.as_deref(),
                map.as_deref(),
                options,
            )
            .map(|m| cliq::api::mapping_json(&m))
        })
    })
    .map_err(err)
}

/// routed_json(src, chip, qasm): the document `cliq map --routed --json` prints.
#[pyfunction]
#[pyo3(signature = (src, chip, qasm=false, path=None))]
fn routed_json(
    py: Python<'_>,
    src: &str,
    chip: &str,
    qasm: bool,
    path: Option<String>,
) -> PyResult<String> {
    let (src, chip) = (src.to_owned(), chip.to_owned());
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::routed(program(&src, qasm), &chip).map(|r| cliq::api::routed_json(&r))
        })
    })
    .map_err(err)
}

#[pyfunction]
#[pyo3(signature = (src, chip=None, map=None, v3=true, qasm=false, minimize="swaps", path=None))]
#[allow(clippy::too_many_arguments)]
fn mapped_qasm(
    py: Python<'_>,
    src: &str,
    chip: Option<String>,
    map: Option<String>,
    v3: bool,
    qasm: bool,
    minimize: &str,
    path: Option<String>,
) -> PyResult<(String, Vec<String>)> {
    let src = src.to_owned();
    let minimize = cliq::api::Minimize::parse(minimize).map_err(err)?;
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::cliq_to_mapped_qasm_with(
                program(&src, qasm),
                chip.as_deref(),
                map.as_deref(),
                v3,
                minimize,
            )
        })
    })
    .map_err(err)
}

/// chips() -> [(name or pattern, description)]
#[pyfunction]
fn chips() -> Vec<(String, String)> {
    cliq::api::chips()
}

fn backend_from(name: &str) -> PyResult<cliq::api::Backend> {
    use cliq::api::Backend;
    match name.to_ascii_lowercase().as_str() {
        "statevector" | "state_vector" => Ok(Backend::StateVector),
        "density" | "density_matrix" => Ok(Backend::Density),
        "stabilizer" => Ok(Backend::Stabilizer),
        "mps" => Ok(Backend::Mps),
        other => Err(PyValueError::new_err(format!(
            "Unknown backend '{other}': use statevector, density, stabilizer or mps"
        ))),
    }
}

/// run_json(src, backend, seed, shots, expect, qubits, memory, state, q0_right, bond_dim, cutoff,
/// qasm) -> (json text, warnings): the document `cliq --json` prints on that backend.
#[pyfunction]
#[pyo3(signature = (src, backend, seed, shots=None, expect=Vec::new(), qubits=None, memory=false,
                    state=true, q0_right=false, bond_dim=None, cutoff=None, qasm=false,
                    chip=None, map=None, minimize="swaps",
                    noise=None, legacy_seed=false, path=None, mitigate=None, approximate=false))]
#[allow(clippy::too_many_arguments)]
fn run_json(
    py: Python<'_>,
    src: &str,
    backend: &str,
    seed: u64,
    shots: Option<usize>,
    expect: Vec<String>,
    qubits: Option<Vec<usize>>,
    memory: bool,
    state: bool,
    q0_right: bool,
    bond_dim: Option<usize>,
    cutoff: Option<f64>,
    qasm: bool,
    chip: Option<String>,
    map: Option<String>,
    minimize: &str,
    noise: Option<String>,
    legacy_seed: bool,
    path: Option<String>,
    mitigate: Option<String>,
    approximate: bool,
) -> PyResult<(String, Vec<String>)> {
    let req = cliq::api::JsonRequest {
        mitigate,
        approximate,
        backend: backend_from(backend)?,
        seed,
        shots,
        expect,
        qubits,
        memory,
        state,
        q0_right,
        bond_dim,
        cutoff,
        on: placement(chip, map, minimize, noise, legacy_seed)?,
    };
    let src = src.to_owned();
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::run_json(program(&src, qasm), &req)
        })
    })
    .map_err(err)
}

/// mitigate(src, observables, method, seed, shots, q0_right, qasm, chip, map, minimize, noise,
/// path) -> (the "mitigation" JSON of `cliq --json --mitigate`, warnings)
#[pyfunction]
#[pyo3(signature = (src, observables, method, seed, shots, q0_right, qasm, chip, map, minimize,
                    noise, path))]
#[allow(clippy::too_many_arguments)]
fn mitigate(
    py: Python<'_>,
    src: &str,
    observables: Vec<String>,
    method: &str,
    seed: u64,
    shots: Option<usize>,
    q0_right: bool,
    qasm: bool,
    chip: Option<String>,
    map: Option<String>,
    minimize: &str,
    noise: Option<String>,
    path: Option<String>,
) -> PyResult<(String, Vec<String>)> {
    let on = placement(chip, map, minimize, noise, false)?;
    let (src, method) = (src.to_owned(), method.to_owned());
    py.detach(move || {
        beside(path.as_deref(), || {
            cliq::api::mitigate(
                program(&src, qasm),
                &observables,
                &method,
                shots,
                seed,
                q0_right,
                &on,
            )
        })
    })
    .map_err(err)
}

/// vqe(src, hamiltonian, iterations, optimizer, zero_start, seed, path, noise, mitigate, shots) ->
/// (qubits, params, energy, exact, theta, iterations, evaluations, history, circuit, warnings,
/// ideal energy, ((mitigated energy, its error), (measured energy, its error)))
#[pyfunction]
#[pyo3(signature = (src, hamiltonian, iterations=300, optimizer="bfgs", zero_start=false, seed=None,
                    path=None, noise=None, mitigate=None, shots=None))]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn vqe(
    py: Python<'_>,
    src: &str,
    hamiltonian: &str,
    iterations: usize,
    optimizer: &str,
    zero_start: bool,
    seed: Option<u64>,
    path: Option<String>,
    noise: Option<String>,
    mitigate: Option<String>,
    shots: Option<usize>,
) -> PyResult<(
    usize,
    usize,
    f64,
    Option<f64>,
    Vec<f64>,
    usize,
    usize,
    Vec<f64>,
    String,
    Vec<String>,
    Option<f64>,
    (Option<(f64, f64)>, Option<(f64, f64)>),
)> {
    let (src, ham, opt) = (src.to_owned(), hamiltonian.to_owned(), optimizer.to_owned());
    let r = py
        .detach(move || {
            beside(path.as_deref(), || {
                let how = cliq::api::VqeNoise {
                    on: cliq::api::Placement {
                        noise,
                        ..Default::default()
                    },
                    mitigate,
                    shots,
                };
                cliq::api::vqe_with(&src, &ham, iterations, &opt, zero_start, seed, &how)
            })
        })
        .map_err(err)?;
    Ok((
        r.qubits,
        r.params,
        r.energy,
        r.exact,
        r.theta,
        r.iterations,
        r.evaluations,
        r.history,
        r.circuit,
        r.warnings,
        r.ideal_energy,
        (r.mitigated, r.measured),
    ))
}

#[pyfunction]
fn uccsd(electrons: usize, qubits: usize) -> PyResult<(String, usize)> {
    cliq::api::uccsd(electrons, qubits).map_err(err)
}

#[pyfunction]
#[pyo3(signature = (edges, layers=1))]
fn maxcut(edges: &str, layers: usize) -> PyResult<(String, String)> {
    cliq::api::maxcut(edges, layers).map_err(err)
}

#[pyfunction]
fn hamiltonian(text: &str) -> PyResult<String> {
    cliq::api::hamiltonian(text).map_err(err)
}

/// hardware(args, stdin) -> (ok, stdout, stderr): one of the hardware or helper commands
/// (`run`, `preflight`, `devices`, `job`, `jobs`, `login`, `logout`, `tokens`, `stats`,
/// `estimate`, `explain`, `doctor`) with the command line's arguments. It never asks a question
/// and never submits a job unless `--yes` is among the arguments. `folder` is that of the circuit
/// file, when the one in `args` is a copy of it.
#[pyfunction]
#[pyo3(signature = (args, stdin=String::new(), folder=None))]
fn hardware(
    py: Python<'_>,
    args: Vec<String>,
    stdin: String,
    folder: Option<String>,
) -> PyResult<(bool, String, String)> {
    let r = py
        .detach(move || match folder {
            Some(f) => cliq::api::in_copy_of(f, || cliq::api::hardware(&args, &stdin)),
            None => cliq::api::hardware(&args, &stdin),
        })
        .map_err(err)?;
    Ok((r.ok, r.stdout, r.stderr))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", cliq::api::version())?;
    m.add_function(wrap_pyfunction!(simulate, m)?)?;
    m.add_function(wrap_pyfunction!(expectation, m)?)?;
    m.add_function(wrap_pyfunction!(noise_report, m)?)?;
    m.add_function(wrap_pyfunction!(qubits, m)?)?;
    m.add_function(wrap_pyfunction!(default_seed, m)?)?;
    m.add_function(wrap_pyfunction!(qasm_to_cliq, m)?)?;
    m.add_function(wrap_pyfunction!(cliq_to_qasm, m)?)?;
    m.add_function(wrap_pyfunction!(run_json, m)?)?;
    m.add_function(wrap_pyfunction!(mapping_json, m)?)?;
    m.add_function(wrap_pyfunction!(mapped_qasm, m)?)?;
    m.add_function(wrap_pyfunction!(routed_json, m)?)?;
    m.add_function(wrap_pyfunction!(chips, m)?)?;
    m.add_function(wrap_pyfunction!(vqe, m)?)?;
    m.add_function(wrap_pyfunction!(mitigate, m)?)?;
    m.add_function(wrap_pyfunction!(uccsd, m)?)?;
    m.add_function(wrap_pyfunction!(maxcut, m)?)?;
    m.add_function(wrap_pyfunction!(hamiltonian, m)?)?;
    m.add_function(wrap_pyfunction!(hardware, m)?)?;
    Ok(())
}
