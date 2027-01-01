//! Tests of the VQE extras (ADR-059): tied knobs, the optimisers inside VQE, the UCCSD and
//! QAOA circuits, and OpenFermion import. The reference numbers in `tests/fixtures` come from
//! OpenFermion, Qiskit and SciPy (`experiments/vqe_extras_reference.py`).

use super::*;
use crate::native::chem;

// ---- a small JSON reader for the fixtures --------------------------------------------------------

#[derive(Debug, Clone)]
enum Json {
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> &Json {
        match self {
            Json::Obj(o) => {
                &o.iter()
                    .find(|(k, _)| k == key)
                    .unwrap_or_else(|| panic!("no {key}"))
                    .1
            }
            _ => panic!("not an object"),
        }
    }
    fn try_get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn num(&self) -> f64 {
        match self {
            Json::Num(n) => *n,
            _ => panic!("not a number"),
        }
    }
    fn str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => panic!("not a string"),
        }
    }
    fn arr(&self) -> &[Json] {
        match self {
            Json::Arr(a) => a,
            _ => panic!("not an array"),
        }
    }
    fn floats(&self) -> Vec<f64> {
        self.arr().iter().map(Json::num).collect()
    }
}

fn parse_json(text: &str) -> Json {
    fn value(b: &[u8], i: &mut usize) -> Json {
        while b[*i].is_ascii_whitespace() {
            *i += 1;
        }
        match b[*i] {
            b'{' => {
                *i += 1;
                let mut o = Vec::new();
                loop {
                    while b[*i].is_ascii_whitespace() || b[*i] == b',' {
                        *i += 1;
                    }
                    if b[*i] == b'}' {
                        *i += 1;
                        return Json::Obj(o);
                    }
                    let Json::Str(k) = value(b, i) else {
                        panic!("key")
                    };
                    while b[*i] == b':' || b[*i].is_ascii_whitespace() {
                        *i += 1;
                    }
                    o.push((k, value(b, i)));
                }
            }
            b'[' => {
                *i += 1;
                let mut a = Vec::new();
                loop {
                    while b[*i].is_ascii_whitespace() || b[*i] == b',' {
                        *i += 1;
                    }
                    if b[*i] == b']' {
                        *i += 1;
                        return Json::Arr(a);
                    }
                    a.push(value(b, i));
                }
            }
            b'"' => {
                let start = *i + 1;
                *i = start;
                while b[*i] != b'"' {
                    *i += 1;
                }
                *i += 1;
                Json::Str(String::from_utf8(b[start..*i - 1].to_vec()).unwrap())
            }
            _ => {
                let start = *i;
                while !matches!(b[*i], b',' | b']' | b'}') && !b[*i].is_ascii_whitespace() {
                    *i += 1;
                }
                Json::Num(std::str::from_utf8(&b[start..*i]).unwrap().parse().unwrap())
            }
        }
    }
    value(text.as_bytes(), &mut 0)
}

fn fixtures() -> Json {
    parse_json(include_str!("../../tests/fixtures/vqe_extras.json"))
}

fn fixture_file(name: &str) -> &'static str {
    match name {
        "h2.of" => include_str!("../../tests/fixtures/h2.of"),
        "lih_cas.of" => include_str!("../../tests/fixtures/lih_cas.of"),
        "lih.of" => include_str!("../../tests/fixtures/lih.of"),
        _ => panic!("{name}"),
    }
}

// ---- helpers ---------------------------------------------------------------------------------------

fn circuit(src: &str) -> Ansatz {
    VQE_MODE.with(|m| m.set(true));
    let c = parse_circuit(src);
    VQE_MODE.with(|m| m.set(false));
    build_ansatz(&c.unwrap_or_else(|| panic!("does not parse:\n{src}"))).unwrap()
}

fn molecule(name: &str) -> (Hamiltonian, usize, usize, f64, Json) {
    let m = fixtures().get("molecules").get(name).clone();
    let text = chem::openfermion_to_hamiltonian(fixture_file(m.get("file").str())).unwrap();
    let h = parse_hamiltonian(&text).unwrap();
    let (n, e, fci) = (
        m.get("qubits").num() as usize,
        m.get("electrons").num() as usize,
        m.get("fci").num(),
    );
    (h, n, e, fci, m)
}

fn minimise_opts(
    a: &Ansatz,
    h: &Hamiltonian,
    n: usize,
    iters: usize,
    opts: Options,
    threads: usize,
    seed: u64,
) -> Run {
    let c = Compiled::new(&h.compile(n), n);
    minimise_with(a, &c, n, iters, &mut Rng64::new(seed), threads, opts)
}

const ALL: [Optimizer; 4] = [
    Optimizer::Bfgs,
    Optimizer::Lbfgs,
    Optimizer::Cobyla,
    Optimizer::Spsa,
];

// ---- tied knobs ------------------------------------------------------------------------------------

#[test]
fn knob_names_are_split_from_expressions() {
    assert_eq!(split_knob_name("@"), ("@".into(), None));
    assert_eq!(split_knob_name("@g0"), ("@".into(), Some("g0".into())));
    assert_eq!(
        split_knob_name("2*@b_1+0.5"),
        ("2*@+0.5".into(), Some("b_1".into()))
    );
    assert_eq!(split_knob_name("-@/2"), ("-@/2".into(), None));
    assert_eq!(split_knob_name("pi"), ("pi".into(), None));
}

#[test]
fn gates_with_the_same_name_share_a_knob() {
    let a = circuit("Ry(@a) [0]\nRy(@b) [1]\nRx(2*@a) [0]\nRy(@) [1]\nRz(-@a) [1]\n");
    assert_eq!(a.params, 3);
    let ks: Vec<usize> = a.steps.iter().map(|s| s.slot.as_ref().unwrap().k).collect();
    assert_eq!(ks, vec![0, 1, 0, 2, 0]);
}

#[test]
fn tied_gradient_is_the_sum_over_the_gates_and_matches_differences() {
    let a = circuit("H [0,1]\nRy(@a) [0]\nX [0] [1]\nRx(-3*@a+0.2) [1]\nRz(@b) [0]\nRy(@a) [1]\n");
    assert_eq!(a.params, 2);
    let h = parse_hamiltonian("0.7*X0*Y1 - 1.3*Z0*Z1 + 0.4*Y1 + 2*I").unwrap();
    let terms = h.compile(2);
    let c = Compiled::new(&terms, 2);
    let mut rng = Rng64::new(3);
    for _ in 0..5 {
        let theta: Vec<f64> = (0..2).map(|_| rng.unit() * 6.0 - 3.0).collect();
        let (e, g) = a.energy_and_gradient(2, &c, &theta);
        let plain = |t: &[f64]| energy(&terms, &a.prepare(2, t).a);
        assert!((e - plain(&theta)).abs() < 1e-12);
        let fd = gradient(&mut |t: &[f64]| plain(t), &theta);
        for k in 0..2 {
            assert!((g[k] - fd[k]).abs() < 1e-8, "{k}: {} vs {}", g[k], fd[k]);
        }
    }
}

#[test]
fn named_linear_angles_have_exact_slopes() {
    let s = Slot {
        k: 0,
        kind: Kind::Rz,
        expr: "-2.5*@+0.75".into(),
        named: true,
    };
    for theta in [-3.0, 0.0, 0.3, 17.0] {
        let (a, d) = s.angle_and_slope(theta);
        assert!((a - (-2.5 * theta + 0.75)).abs() < 1e-12);
        assert_eq!(d, -2.5);
    }
    // a nonlinear one falls back to central differences
    let s = Slot {
        k: 0,
        kind: Kind::Rz,
        expr: "sin(@)".into(),
        named: true,
    };
    let (_, d) = s.angle_and_slope(0.4);
    assert!((d - 0.4_f64.cos()).abs() < 1e-8);
}

#[test]
fn a_gate_may_not_use_two_knobs() {
    VQE_MODE.with(|m| m.set(true));
    let c = parse_circuit("Ry(@a+@b) [0]\n");
    VQE_MODE.with(|m| m.set(false));
    assert!(c.is_none());
}

// ---- optimisers inside VQE ---------------------------------------------------------------------------

#[test]
fn every_optimiser_finds_the_ground_state_of_a_small_problem() {
    let a = circuit("Ry(@) [0]\nRy(@) [1]\nX [0] [1]\nRy(@) [0]\n");
    let h = parse_hamiltonian("Z0 Z1 + 0.5*X0 X1 + 0.3*Z0").unwrap();
    let exact = ground_energy(&h, 2).unwrap();
    for o in ALL {
        let r = minimise_opts(
            &a,
            &h,
            2,
            400,
            Options {
                optimizer: o,
                zero_start: false,
                mitigate: None,
            },
            4,
            SEED,
        );
        let tol = if o == Optimizer::Spsa { 1e-4 } else { 1e-9 };
        assert!(
            (r.energy - exact).abs() < tol,
            "{o:?}: {} vs {exact}",
            r.energy
        );
        assert!(
            r.energy >= exact - 1e-12,
            "{o:?} went below the ground energy"
        );
    }
}

#[test]
fn results_do_not_depend_on_the_thread_count_for_any_optimiser() {
    let a =
        circuit("H [0,1,2]\nRy(@) [0]\nRx(@) [1]\nX [0] [1]\nRz(@) [2]\nX [1] [2]\nRy(@) [0,2]\n");
    let h = parse_hamiltonian("0.7*X0*Y1 - 1.3*Z0*Z2 + 0.4*Y2 + 0.25*X1*X2 - 0.6*Z1").unwrap();
    for o in ALL {
        let opts = Options {
            optimizer: o,
            zero_start: false,
            mitigate: None,
        };
        let one = minimise_opts(&a, &h, 3, 60, opts, 1, SEED);
        let many = minimise_opts(&a, &h, 3, 60, opts, 8, SEED);
        assert_eq!(one.theta, many.theta, "{o:?}");
        assert_eq!(one.energy, many.energy, "{o:?}");
        assert_eq!(one.iterations, many.iterations, "{o:?}");
        assert_eq!(one.history, many.history, "{o:?}");
    }
}

#[test]
fn seeds_repeat_runs_and_change_them() {
    let a =
        circuit("H [0,1,2]\nRy(@) [0]\nRx(@) [1]\nX [0] [1]\nRz(@) [2]\nX [1] [2]\nRy(@) [0,2]\n");
    let h = parse_hamiltonian("0.7*X0*Y1 - 1.3*Z0*Z2 + 0.4*Y2 + 0.25*X1*X2 - 0.6*Z1").unwrap();
    for o in ALL {
        let opts = Options {
            optimizer: o,
            zero_start: false,
            mitigate: None,
        };
        let a1 = minimise_opts(&a, &h, 3, 40, opts, 2, 11);
        let a2 = minimise_opts(&a, &h, 3, 40, opts, 2, 11);
        let b = minimise_opts(&a, &h, 3, 40, opts, 2, 12);
        assert_eq!(a1.theta, a2.theta, "{o:?} repeats");
        assert_eq!(a1.history, a2.history, "{o:?} repeats");
        assert_ne!(a1.history, b.history, "{o:?} ignores the seed");
    }
}

#[test]
fn zero_start_begins_at_the_zero_point() {
    let a = circuit("X [0]\nRy(@) [0,1]\nRz(@) [1]\n");
    let h = parse_hamiltonian("Z0 + Z1").unwrap();
    let r = minimise_opts(
        &a,
        &h,
        2,
        0,
        Options {
            optimizer: Optimizer::Lbfgs,
            zero_start: true,
            mitigate: None,
        },
        1,
        SEED,
    );
    // with no iterations the best start is returned; the zero start of |10> has energy 0
    assert!(r.energy <= 0.0 + 1e-12);
    let c = Compiled::new(&h.compile(2), 2);
    assert!((c.energy(&a.prepare(2, &[0.0, 0.0]).a) - 0.0).abs() < 1e-15);
}

// ---- UCCSD --------------------------------------------------------------------------------------------

#[test]
fn excitation_lists_have_the_expected_size() {
    // (electrons, spin orbitals) -> singles + doubles, spin-conserving
    let count = |e, q| chem::excitations(e, q).len();
    assert_eq!(count(2, 4), 3);
    assert_eq!(count(2, 6), 8); // 4 singles, 4 doubles
    assert_eq!(count(4, 8), 8 + 18); // 8 singles, 18 doubles, counted by an independent script
}

#[test]
fn each_excitation_has_two_or_eight_commuting_strings() {
    for (e, q) in [(2usize, 4usize), (2, 6), (4, 8)] {
        for ex in chem::excitations(e, q) {
            let g = chem::generator(&ex, q);
            assert_eq!(g.len(), if ex.from.len() == 1 { 2 } else { 8 }, "{ex:?}");
            for (_, r) in &g {
                assert!((r.abs() - if ex.from.len() == 1 { 0.5 } else { 0.125 }).abs() < 1e-12);
            }
            for (i, (a, _)) in g.iter().enumerate() {
                for (b, _) in &g[i + 1..] {
                    let anti = a
                        .iter()
                        .zip(b)
                        .filter(|(x, y)| **x != 0 && **y != 0 && x != y)
                        .count();
                    assert_eq!(anti % 2, 0, "strings of {ex:?} anticommute");
                }
            }
        }
    }
}

#[test]
fn uccsd_energies_match_openfermion_and_qiskit() {
    for name in ["h2", "lih_cas", "lih"] {
        let (h, n, e, _, m) = molecule(name);
        let (src, knobs) = chem::uccsd_circuit(e, n).unwrap();
        let a = circuit(&src);
        assert_eq!(a.params, knobs);
        assert_eq!(knobs as f64, m.get("uccsd").get("knobs").num(), "{name}");
        let c = Compiled::new(&h.compile(n), n);
        for check in m.get("uccsd").get("checks").arr() {
            let theta = check.get("theta").floats();
            let got = c.energy(&a.prepare(n, &theta).a);
            let want = check.get("energy").num();
            assert!((got - want).abs() < 1e-10, "{name}: {got} vs {want}");
        }
    }
}

#[test]
fn uccsd_gradients_match_differences() {
    for name in ["h2", "lih_cas"] {
        let (h, n, e, _, _) = molecule(name);
        let a = circuit(&chem::uccsd_circuit(e, n).unwrap().0);
        let terms = h.compile(n);
        let c = Compiled::new(&terms, n);
        let mut rng = Rng64::new(5);
        let theta: Vec<f64> = (0..a.params).map(|_| rng.unit() * 0.8 - 0.4).collect();
        let (en, g) = a.energy_and_gradient(n, &c, &theta);
        assert!((en - energy(&terms, &a.prepare(n, &theta).a)).abs() < 1e-11);
        let fd = gradient(&mut |t: &[f64]| c.energy(&a.prepare(n, t).a), &theta);
        for k in 0..a.params {
            assert!(
                (g[k] - fd[k]).abs() < 1e-7,
                "{name} knob {k}: {} vs {}",
                g[k],
                fd[k]
            );
        }
    }
}

#[test]
fn uccsd_reaches_the_fci_energy_with_every_optimiser() {
    for (name, optimisers) in [("h2", &ALL[..]), ("lih_cas", &ALL[..3])] {
        let (h, n, e, fci, _) = molecule(name);
        let a = circuit(&chem::uccsd_circuit(e, n).unwrap().0);
        for &o in optimisers {
            let iters = if o == Optimizer::Cobyla {
                3000
            } else if o == Optimizer::Spsa {
                1500
            } else {
                200
            };
            let r = minimise_opts(
                &a,
                &h,
                n,
                iters,
                Options {
                    optimizer: o,
                    zero_start: true,
                    mitigate: None,
                },
                8,
                SEED,
            );
            let tol = if o == Optimizer::Spsa { 1e-5 } else { 1e-8 };
            assert!(
                (r.energy - fci).abs() < tol,
                "{name} {o:?}: {} vs {fci}",
                r.energy
            );
            // never below the exact energy of the electron sector (which is what FCI is)
            assert!(r.energy >= fci - 1e-9, "{name} {o:?} below FCI");
        }
    }
}

#[test]
fn hartree_fock_is_the_zero_point() {
    for name in ["h2", "lih_cas", "lih"] {
        let (h, n, e, _, m) = molecule(name);
        let a = circuit(&chem::uccsd_circuit(e, n).unwrap().0);
        let c = Compiled::new(&h.compile(n), n);
        let hf = c.energy(&a.prepare(n, &vec![0.0; a.params]).a);
        if let Some(Json::Num(want)) = m.try_get("hf") {
            assert!((hf - want).abs() < 1e-8, "{name}: {hf} vs {want}");
        }
    }
}

#[test]
fn uccsd_rejects_nonsense() {
    assert!(chem::uccsd_circuit(0, 4).is_err());
    assert!(chem::uccsd_circuit(4, 4).is_err());
    assert!(chem::uccsd_circuit(2, 30).is_err());
    assert!(
        chem::uccsd_circuit(1, 2)
            .unwrap_err()
            .contains("excitation")
    );
}

// ---- QAOA ---------------------------------------------------------------------------------------------

fn graph_h(g: &Json) -> (Hamiltonian, usize) {
    let edges = chem::parse_edges(g.get("edges").str()).unwrap();
    let (terms, constant) = chem::maxcut_terms(&edges);
    let text = chem::z_hamiltonian(&terms, constant);
    (
        parse_hamiltonian(&text).unwrap(),
        g.get("qubits").num() as usize,
    )
}

fn qaoa(g: &Json, layers: usize) -> Ansatz {
    let edges = chem::parse_edges(g.get("edges").str()).unwrap();
    let (terms, _) = chem::maxcut_terms(&edges);
    circuit(&chem::qaoa_circuit(
        &terms,
        g.get("qubits").num() as usize,
        layers,
    ))
}

#[test]
fn qaoa_energies_match_qiskit() {
    for g in fixtures().get("qaoa").arr() {
        let (h, n) = graph_h(g);
        let c = Compiled::new(&h.compile(n), n);
        for check in g.get("checks").arr() {
            let p = check.get("p").num() as usize;
            let a = qaoa(g, p);
            assert_eq!(a.params, 2 * p);
            // knobs are g0, b0, g1, b1 ... in the order the circuit names them
            let (betas, gammas) = (check.get("betas").floats(), check.get("gammas").floats());
            let theta: Vec<f64> = (0..p).flat_map(|l| [gammas[l], betas[l]]).collect();
            let got = c.energy(&a.prepare(n, &theta).a);
            let want = check.get("energy").num();
            assert!(
                (got - want).abs() < 1e-10,
                "{} p={p}: {got} vs {want}",
                g.get("name").str()
            );
        }
    }
}

#[test]
fn maxcut_ground_energy_is_minus_the_best_cut() {
    for g in fixtures().get("qaoa").arr() {
        let (h, n) = graph_h(g);
        let best = ground_energy(&h, n).unwrap();
        assert!(
            (best + g.get("max_cut").num()).abs() < 1e-10,
            "{}",
            g.get("name").str()
        );
    }
}

#[test]
fn qaoa_optimisation_reaches_the_best_energy_for_its_depth() {
    for g in fixtures().get("qaoa").arr() {
        let (h, n) = graph_h(g);
        for p in [1usize, 2] {
            let a = qaoa(g, p);
            let want = g.get("best").get(&p.to_string()).num();
            // QAOA landscapes have local minima, so 8 starts can all miss the best one. No
            // optimiser may go below the best energy; each exact optimiser must reach it for
            // some seed among sixty (which seed does not matter, and this does not depend on
            // the floating-point details of one platform).
            for o in [Optimizer::Bfgs, Optimizer::Lbfgs, Optimizer::Cobyla] {
                let iters = if o == Optimizer::Cobyla { 1500 } else { 300 };
                let mut found = f64::INFINITY;
                for seed in 0..60 {
                    let r = minimise_opts(
                        &a,
                        &h,
                        n,
                        iters,
                        Options {
                            optimizer: o,
                            zero_start: false,
                            mitigate: None,
                        },
                        8,
                        SEED + seed,
                    );
                    assert!(
                        r.energy >= want - 1e-9,
                        "{} p={p} {o:?} below the best",
                        g.get("name").str()
                    );
                    found = found.min(r.energy);
                    if (found - want).abs() < 1e-6 {
                        break;
                    }
                }
                assert!(
                    (found - want).abs() < 1e-6,
                    "{} p={p} {o:?}: best found {found} vs {want}",
                    g.get("name").str()
                );
            }
            // SPSA is rough: it must not go below the best, and must get most of the way
            let r = minimise_opts(
                &a,
                &h,
                n,
                800,
                Options {
                    optimizer: Optimizer::Spsa,
                    zero_start: false,
                    mitigate: None,
                },
                8,
                SEED,
            );
            assert!(
                r.energy >= want - 1e-9 && r.energy <= 0.75 * want,
                "{} spsa {} vs {want}",
                g.get("name").str(),
                r.energy
            );
        }
    }
}

#[test]
fn qaoa_gets_better_with_depth_and_never_beats_the_cut() {
    for g in fixtures().get("qaoa").arr() {
        let (p1, p2) = (g.get("best").get("1").num(), g.get("best").get("2").num());
        assert!(p2 <= p1 + 1e-9);
        assert!(p2 >= -g.get("max_cut").num() - 1e-9);
    }
}

#[test]
fn qaoa_accepts_a_general_ising_hamiltonian() {
    let h = parse_hamiltonian("1.5*Z0 Z1 - 0.5*Z1 Z2 + 0.8*Z2 + 3*I").unwrap();
    let terms: chem::ZTerms = h
        .terms
        .iter()
        .filter(|(_, o)| !o.is_empty())
        .map(|(c, o)| (*c, o.iter().map(|&(_, q)| q).collect()))
        .collect();
    let a = circuit(&chem::qaoa_circuit(&terms, 3, 2));
    let c = Compiled::new(&h.compile(3), 3);
    let r = minimise_opts(&a, &h, 3, 300, Options::default(), 8, SEED);
    let exact = ground_energy(&h, 3).unwrap();
    assert!(r.energy >= exact - 1e-12 && r.energy < exact + 1.0);
    // the energy at the all-zero knobs is that of |+++>: the mean of the diagonal
    let plus = c.energy(&a.prepare(3, &[0.0; 4]).a);
    assert!((plus - 3.0).abs() < 1e-12, "{plus}");
}

#[test]
fn edge_lists_are_checked() {
    assert_eq!(
        chem::parse_edges("0-1, 1-2:2.5").unwrap(),
        vec![(0, 1, 1.0), (1, 2, 2.5)]
    );
    for bad in ["", "0-0", "a-1", "0-1:x", "01", "0-1:inf", "0-5000"] {
        assert!(chem::parse_edges(bad).is_err(), "{bad}");
    }
}

// ---- OpenFermion import -------------------------------------------------------------------------------

#[test]
fn openfermion_text_is_converted() {
    let h = chem::openfermion_to_hamiltonian("(0.5+0j) [X0 Y1] +\n-1.25 [Z0] +\n3.0 []").unwrap();
    assert_eq!(h, "0.5*X0 Y1 - 1.25*Z0 + 3*I");
    let parsed = parse_hamiltonian(&h).unwrap();
    assert_eq!(parsed.terms.len(), 3);
    assert_eq!(parsed.terms[2], (3.0, vec![]));
    let h = chem::openfermion_to_hamiltonian("(-1e-3-1e-18j) [Z2]").unwrap();
    assert_eq!(h, "-0.001*Z2");
    // an identity-only operator still has a qubit to run on
    assert!(parse_hamiltonian(&chem::openfermion_to_hamiltonian("2.0 []").unwrap()).is_ok());
}

#[test]
fn openfermion_errors_name_the_problem() {
    for (text, part) in [
        ("(0.5+0.5j) [Z0]", "imaginary"),
        ("abc [Z0]", "Invalid coefficient"),
        ("0.5 [Q0]", "Invalid Pauli"),
        ("0.5 [Z0", "Missing"),
        ("", "No terms"),
        ("0.5 [Z]", "Invalid Pauli"),
    ] {
        let e = chem::openfermion_to_hamiltonian(text).unwrap_err();
        assert!(e.contains(part), "{text}: {e}");
    }
}

#[test]
fn the_fixture_hamiltonians_have_the_known_ground_energies() {
    for name in ["h2", "lih_cas"] {
        let (h, n, _, fci, m) = molecule(name);
        // the lowest energy over all electron numbers is at most the N-electron one
        assert!(ground_energy(&h, n).unwrap() <= fci + 1e-9, "{name}");
        let terms = h.terms.len();
        let of_terms = fixture_file(m.get("file").str()).matches('[').count();
        assert_eq!(terms, of_terms, "{name}");
    }
    assert_eq!(
        molecule("lih").0.terms.len(),
        fixture_file("lih.of").matches('[').count()
    );
}

#[test]
fn hamiltonian_files_take_either_syntax() {
    assert_eq!(
        chem::hamiltonian_from_text("Z0 Z1\n  + 0.5*X0 X1\n").unwrap(),
        "Z0 Z1 + 0.5*X0 X1"
    );
    assert!(chem::hamiltonian_from_text("  \n").is_err());
    assert!(
        chem::hamiltonian_from_text("0.5 [Z0]")
            .unwrap()
            .starts_with("0.5*Z0")
    );
}
