//! `cliq check <file.cliq>`: grades a guide-book exercise (see `book/`).
//!
//! Each exercise file names itself on a line `# exercise: 2.1`. The checker runs the reader's
//! circuit on its own test cases (prepared input states, swapped-in oracles or errors, several
//! measurement seeds), compares the result with the goal, and says what is off and how to fix it.

use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::process::ExitCode;

use super::route::Chip;

use super::{
    C, CYAN, Circuit, GREEN, JavaRandom, Op, Outcomes, RED, Rng, Session, State, YELLOW, draw,
    parse_circuit, report_parse_failure, route, unflagged_parameters, vqe,
};

/// Colour only where the rest of CLIQ's new output uses it (a terminal, no `NO_COLOR`).
fn paint(color: &str, text: &str) -> String {
    if draw::color() {
        super::paint(color, text)
    } else {
        text.to_string()
    }
}

fn info(text: &str) -> String {
    paint(CYAN, text)
}

/// The phrase that marks the line the checker swaps for its own test oracles or errors.
const SLOT: &str = "cliq check swaps this line";
/// Runs per test case when a circuit measures (so both measurement outcomes are seen).
const SEEDS: u64 = 200;
const TOL: f64 = 1e-6;

const USAGE: &str = "\
Usage: cliq check <exercise.cliq> [--hint N]
       cliq check --list

Grades a guide-book exercise (see book/README.md). The file says which exercise it is on a
line like '# exercise: 2.1'. --hint N shows the N-th hint for it.
";

// ---- Exercises -----------------------------------------------------------------------------------

/// What one run of the circuit should end with.
enum Expect {
    /// The whole state, up to a global phase.
    State(Vec<C>),
    /// One qubit on its own (not entangled with the rest), up to a global phase.
    Qubit(usize, [C; 2]),
    /// The chance that the listed qubits read `bits` (averaged over measurement seeds).
    Reads(Vec<usize>, &'static str, Cmp),
    /// The chance of each basis state (averaged over measurement seeds).
    Probs(Vec<f64>, f64),
}

#[derive(Clone, Copy)]
enum Cmp {
    Exactly(f64),
    AtLeast(f64),
}

/// One test: an input state made by `prep` (run before the reader's circuit), the line swapped
/// in at the slot, and what must come out.
struct Case {
    label: String,
    prep: String,
    slot: Option<String>,
    expect: Expect,
}

enum Goal {
    Cases(Vec<Case>),
    /// The circuit as a whole must be this matrix (row `r`, column `c` at `r * 2^n + c`), up to
    /// a global phase. It is run on every basis state.
    Unitary(Vec<C>),
    /// VQE must reach the ground energy of this Hamiltonian within the tolerance.
    Vqe(&'static str, f64),
    /// The `MAP` line must cost at most `best` SWAPs on `chip`, with the gates left as `gates`.
    /// A test proves by trying every mapping that no mapping does better.
    Mapping {
        chip: &'static str,
        gates: &'static str,
        best: usize,
    },
}

#[derive(Default)]
struct Rules {
    /// Only these gates may be used.
    only: Option<&'static [&'static str]>,
    /// These gates may not be used.
    banned: &'static [&'static str],
    /// The circuit must measure.
    measure: bool,
    /// No gate may touch both of these qubits.
    apart: Option<(usize, usize)>,
}

struct Exercise {
    id: &'static str,
    title: &'static str,
    qubits: usize,
    goal: Goal,
    rules: Rules,
    hints: &'static [&'static str],
}

fn c(re: f64, im: f64) -> C {
    C { re, im }
}

fn basis(n: usize, i: usize) -> Vec<C> {
    let mut v = vec![C::ZERO; 1 << n];
    v[i] = C::ONE;
    v
}

fn state(n: usize, amps: &[(usize, C)]) -> Vec<C> {
    let mut v = vec![C::ZERO; 1 << n];
    for &(i, a) in amps {
        v[i] = a;
    }
    v
}

fn one(goal: Expect) -> Goal {
    Goal::Cases(vec![Case {
        label: String::new(),
        prep: String::new(),
        slot: None,
        expect: goal,
    }])
}

/// A one-qubit state made by `prep` on qubit 0, as the checker computes it.
fn qubit_from(prep: &str) -> [C; 2] {
    let circuit = parse_circuit(prep).expect("checker prep parses");
    let s = simulate(&circuit, State::zero(1), 1);
    [s.amps[0], s.amps[1]]
}

/// Test inputs for qubit 0: a few points spread over the Bloch sphere.
const PREPS: [(&str, &str); 5] = [
    ("|0>", "I [0]"),
    ("|1>", "X [0]"),
    ("|+>", "H [0]"),
    ("Ry(1.1) then Rz(0.7)", "Ry(1.1) [0]\nRz(0.7) [0]"),
    ("Ry(2.3) then Rz(-1.9)", "Ry(2.3) [0]\nRz(-1.9) [0]"),
];

fn bits_of(k: usize, width: usize) -> String {
    (0..width)
        .map(|b| {
            if k >> (width - 1 - b) & 1 == 1 {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn qft(n: usize) -> Vec<C> {
    let d = 1usize << n;
    let s = 1.0 / (d as f64).sqrt();
    let mut m = vec![C::ZERO; d * d];
    for r in 0..d {
        for col in 0..d {
            let a = 2.0 * PI * ((r * col) % d) as f64 / d as f64;
            m[r * d + col] = c(s * a.cos(), s * a.sin());
        }
    }
    m
}

fn permutation(n: usize, f: impl Fn(usize) -> usize) -> Vec<C> {
    let d = 1usize << n;
    let mut m = vec![C::ZERO; d * d];
    for col in 0..d {
        m[f(col) * d + col] = C::ONE;
    }
    m
}

#[allow(clippy::too_many_lines, clippy::vec_init_then_push)]
fn exercises() -> Vec<Exercise> {
    let h = FRAC_1_SQRT_2;
    let mut v = Vec::new();

    // ---- 1. Qubits and the X gate
    v.push(Exercise {
        id: "1.1",
        title: "Flip a qubit",
        qubits: 1,
        goal: one(Expect::State(basis(1, 1))),
        rules: Rules::default(),
        hints: &[
            "The X gate swaps 0 and 1. A gate line is the gate name, then the qubit in brackets.",
            "Write X [0] on a line of its own.",
        ],
    });
    v.push(Exercise {
        id: "1.2",
        title: "Write the number 5",
        qubits: 3,
        goal: one(Expect::State(basis(3, 5))),
        rules: Rules::default(),
        hints: &[
            "5 in binary with three digits is 101. Qubit 0 is the leftmost digit.",
            "Qubits 0 and 2 must be 1 and qubit 1 must stay 0. One line can flip two qubits: X [0,2].",
        ],
    });
    v.push(Exercise {
        id: "1.3",
        title: "Flip every bit",
        qubits: 2,
        goal: Goal::Unitary(permutation(2, |x| x ^ 0b11)),
        rules: Rules::default(),
        hints: &[
            "The checker feeds your circuit 00, 01, 10 and 11. Each must come out with both bits flipped.",
            "Flip qubit 0 and qubit 1, whatever they hold: X [0,1].",
        ],
    });

    // ---- 2. Superposition
    v.push(Exercise {
        id: "2.1",
        title: "A fair coin |+>",
        qubits: 1,
        goal: one(Expect::State(vec![c(h, 0.0), c(h, 0.0)])),
        rules: Rules::default(),
        hints: &["The Hadamard gate H turns |0> into an even mix of |0> and |1>."],
    });
    v.push(Exercise {
        id: "2.2",
        title: "The minus state |->",
        qubits: 1,
        goal: one(Expect::State(vec![c(h, 0.0), c(-h, 0.0)])),
        rules: Rules::default(),
        hints: &[
            "H sends |0> to |+> and |1> to |->. Which state do you need to start H from?",
            "Flip to |1> first, then apply H.",
        ],
    });
    v.push(Exercise {
        id: "2.3",
        title: "Every number at once",
        qubits: 3,
        goal: one(Expect::State(vec![c(1.0 / 8f64.sqrt(), 0.0); 8])),
        rules: Rules::default(),
        hints: &[
            "Each qubit needs its own coin flip; the eight combinations then share the chance equally.",
            "An H on every qubit: H [0,1,2], or H [range(3)].",
        ],
    });
    v.push(Exercise {
        id: "2.4",
        title: "Three different qubits",
        qubits: 3,
        goal: one(Expect::State(state(
            3,
            &[
                (2, c(0.5, 0.0)),
                (3, c(-0.5, 0.0)),
                (6, c(0.5, 0.0)),
                (7, c(-0.5, 0.0)),
            ],
        ))),
        rules: Rules::default(),
        hints: &[
            "Build each qubit on its own: qubit 0 is |+>, qubit 1 is |1>, qubit 2 is |->.",
            "Qubit 2 needs X then H, in that order.",
        ],
    });

    // ---- 3. Phase and rotations
    let plus_prep = "H [0]".to_string();
    v.push(Exercise {
        id: "3.1",
        title: "Turn |+> into |-> with a phase gate",
        qubits: 1,
        goal: Goal::Cases(vec![Case {
            label: "starting from |+>".into(),
            prep: plus_prep,
            slot: None,
            expect: Expect::State(vec![c(h, 0.0), c(-h, 0.0)]),
        }]),
        rules: Rules {
            only: Some(&["Z", "S", "Sdg", "T", "Tdg", "Rz", "P", "U1", "RPh", "Rph", "Ph"]),
            ..Rules::default()
        },
        hints: &[
            "The checker already put the qubit in |+>. You only need to change the sign of the |1> part.",
            "Z puts a minus sign on the |1> part. So do two S gates, or Rz(pi).",
        ],
    });
    v.push(Exercise {
        id: "3.2",
        title: "A loaded coin",
        qubits: 1,
        goal: one(Expect::State(vec![
            c((PI / 6.0).cos(), 0.0),
            c((PI / 6.0).sin(), 0.0),
        ])),
        rules: Rules::default(),
        hints: &[
            "Ry(angle) gives cos(angle/2) to |0> and sin(angle/2) to |1>, both positive.",
            "You need sin(angle/2) = 1/2, so angle/2 = pi/6.",
            "Ry(pi/3) [0]",
        ],
    });
    v.push(Exercise {
        id: "3.3",
        title: "Make X out of H and Z",
        qubits: 1,
        goal: Goal::Unitary(permutation(1, |x| x ^ 1)),
        rules: Rules {
            only: Some(&["H", "Z"]),
            ..Rules::default()
        },
        hints: &[
            "H swaps the roles of the two axes: what Z does to |0> and |1>, H Z H does to |+> and |->.",
            "Three gates: H, then Z, then H.",
        ],
    });
    v.push(Exercise {
        id: "3.4",
        title: "A quarter turn of phase: (|0> + i|1>)/sqrt2",
        qubits: 1,
        goal: one(Expect::State(vec![c(h, 0.0), c(0.0, h)])),
        rules: Rules::default(),
        hints: &[
            "Start from |+>, then multiply the |1> part by i.",
            "S multiplies the |1> part by i. H then S.",
        ],
    });

    // ---- 4. Measurement
    v.push(Exercise {
        id: "4.1",
        title: "Reset a qubit",
        qubits: 1,
        goal: Goal::Cases(
            PREPS
                .iter()
                .map(|(label, prep)| Case {
                    label: format!("starting from {label}"),
                    prep: (*prep).to_string(),
                    slot: None,
                    expect: Expect::Qubit(0, [C::ONE, C::ZERO]),
                })
                .collect(),
        ),
        rules: Rules {
            measure: true,
            ..Rules::default()
        },
        hints: &[
            "You do not know the state, so no fixed gate can do it. Measure first: then the qubit is surely 0 or 1.",
            "After MEASURE [0], use an if block to flip the qubit only when it read 1.",
            "MEASURE [0], then: if [0] == 1: / X [0] / endif",
        ],
    });
    v.push(Exercise {
        id: "4.2",
        title: "A random number from 0 to 3",
        qubits: 2,
        goal: one(Expect::Probs(vec![0.25; 4], 0.1)),
        rules: Rules::default(),
        hints: &[
            "Each of 00, 01, 10 and 11 needs a 1 in 4 chance. Two fair coins do that.",
            "H on both qubits, then MEASURE [0,1] if you want to see a number.",
        ],
    });
    v.push(Exercise {
        id: "4.3",
        title: "Read the plus/minus basis",
        qubits: 1,
        goal: Goal::Cases(vec![
            Case {
                label: "starting from |+>".into(),
                prep: "H [0]".into(),
                slot: None,
                expect: Expect::Reads(vec![0], "0", Cmp::Exactly(1.0)),
            },
            Case {
                label: "starting from |->".into(),
                prep: "X [0]\nH [0]".into(),
                slot: None,
                expect: Expect::Reads(vec![0], "1", Cmp::Exactly(1.0)),
            },
        ]),
        rules: Rules {
            measure: true,
            ..Rules::default()
        },
        hints: &[
            "MEASURE only tells 0 from 1. Turn |+> into |0> and |-> into |1> before you measure.",
            "H does that turn. H [0], then MEASURE [0].",
        ],
    });

    // ---- 5. Entanglement
    v.push(Exercise {
        id: "5.1",
        title: "A Bell pair",
        qubits: 2,
        goal: one(Expect::State(state(2, &[(0, c(h, 0.0)), (3, c(h, 0.0))]))),
        rules: Rules::default(),
        hints: &[
            "Put qubit 0 in a superposition, then copy its value onto qubit 1 with a controlled X.",
            "H [0], then X [0] [1].",
        ],
    });
    v.push(Exercise {
        id: "5.2",
        title: "The singlet (|01> - |10>)/sqrt2",
        qubits: 2,
        goal: one(Expect::State(state(2, &[(1, c(h, 0.0)), (2, c(-h, 0.0))]))),
        rules: Rules::default(),
        hints: &[
            "Start from a Bell pair. An X on one qubit turns |00>+|11> into |01>+|10>.",
            "A minus sign between the two parts comes from preparing |-> instead of |+> before the CNOT.",
            "X [0], H [0], X [0] [1], X [1].",
        ],
    });
    v.push(Exercise {
        id: "5.3",
        title: "A 4-qubit GHZ state",
        qubits: 4,
        goal: one(Expect::State(state(4, &[(0, c(h, 0.0)), (15, c(h, 0.0))]))),
        rules: Rules::default(),
        hints: &[
            "Like a Bell pair, but qubit 0 must be copied onto three qubits.",
            "H [0], then X [0] [1], X [1] [2], X [2] [3] (or three CNOTs all controlled by qubit 0).",
        ],
    });
    v.push(Exercise {
        id: "5.4",
        title: "SWAP from three CNOTs",
        qubits: 2,
        goal: Goal::Unitary(permutation(2, |x| ((x & 1) << 1) | (x >> 1))),
        rules: Rules {
            only: Some(&["X"]),
            ..Rules::default()
        },
        hints: &[
            "Use only X gates with a control: X [a] [b]. Think of the XOR trick for swapping two numbers.",
            "a ^= b, b ^= a, a ^= b: X [1] [0], X [0] [1], X [1] [0].",
        ],
    });
    v.push(Exercise {
        id: "5.5",
        title: "Challenge: the W state",
        qubits: 3,
        goal: one(Expect::State(state(
            3,
            &[
                (1, c(1.0 / 3f64.sqrt(), 0.0)),
                (2, c(1.0 / 3f64.sqrt(), 0.0)),
                (4, c(1.0 / 3f64.sqrt(), 0.0)),
            ],
        ))),
        rules: Rules::default(),
        hints: &[
            "Give qubit 0 a 1/3 chance of being 1 with Ry. In the other 2/3, share the 1 between qubits 1 and 2.",
            "Ry(1.2309594173407747) [0] gives qubit 0 the chance 1/3 of reading 1 (the angle is 2*acos(sqrt(2/3))).",
            "When qubit 0 is 0, split qubit 1 with a controlled Ry(pi/2) (flip qubit 0 around it to control on 0). Then flip qubit 2 when qubits 0 and 1 are both 0.",
        ],
    });

    // ---- 6. Teleportation and superdense coding
    v.push(Exercise {
        id: "6.1",
        title: "Teleport a qubit",
        qubits: 3,
        goal: Goal::Cases(
            PREPS
                .iter()
                .map(|(label, prep)| Case {
                    label: format!("message {label}"),
                    prep: (*prep).to_string(),
                    slot: None,
                    expect: Expect::Qubit(2, qubit_from(prep)),
                })
                .collect(),
        ),
        rules: Rules {
            measure: true,
            apart: Some((0, 2)),
            banned: &["SWAP", "ISWAP"],
            ..Rules::default()
        },
        hints: &[
            "Three steps: share a Bell pair on qubits 1 and 2; Alice mixes qubit 0 into it and measures 0 and 1; Bob fixes qubit 2 with those two bits.",
            "Alice: X [0] [1], H [0], MEASURE [0,1].",
            "Bob: if [1] == 1: X [2]; and if [0] == 1: Z [2]. The X fix comes first.",
        ],
    });
    let dense = [("I", "00"), ("X", "01"), ("Z", "10"), ("Y", "11")];
    v.push(Exercise {
        id: "6.2",
        title: "Superdense coding: read two bits from one qubit",
        qubits: 2,
        goal: Goal::Cases(
            dense
                .iter()
                .map(|(g, bits)| Case {
                    label: format!("Alice sends {bits} (she applies {g} to qubit 0)"),
                    prep: String::new(),
                    slot: Some(format!("{g} [0]")),
                    expect: Expect::Reads(vec![0, 1], bits, Cmp::Exactly(1.0)),
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "Bob must turn each of the four Bell states back into a plain number. Undo the steps that made the Bell pair, in reverse order.",
            "X [0] [1], then H [0].",
        ],
    });

    // ---- 7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani
    let dj = [
        ("f(x) = 0 (constant)", "I [3]", 1.0),
        ("f(x) = 1 (constant)", "X [3]", 1.0),
        ("f(x) = x0 (balanced)", "X [0] [3]", 0.0),
        (
            "f(x) = x0 xor x1 xor x2 (balanced)",
            "ORACLE [0,1,2] [3] b[001,010,100,111]",
            0.0,
        ),
        (
            "f marks 000, 011, 101, 110 (balanced)",
            "ORACLE [0,1,2] [3] b[000,011,101,110]",
            0.0,
        ),
    ];
    v.push(Exercise {
        id: "7.1",
        title: "Deutsch-Jozsa: constant or balanced?",
        qubits: 4,
        goal: Goal::Cases(
            dj.iter()
                .map(|(label, slot, p)| Case {
                    label: (*label).to_string(),
                    prep: String::new(),
                    slot: Some((*slot).to_string()),
                    expect: Expect::Reads(vec![0, 1, 2], "000", Cmp::Exactly(*p)),
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "Put the answer qubit 3 in |-> so the oracle's flip becomes a minus sign (phase kickback). Put the inputs in superposition before the oracle.",
            "Before the oracle: X [3], H [3], H [0,1,2]. After it: H [0,1,2], then measure qubits 0 to 2.",
        ],
    });
    let bv = [0b101usize, 0b011, 0b110, 0b111, 0b100];
    v.push(Exercise {
        id: "7.2",
        title: "Bernstein-Vazirani: find the secret string",
        qubits: 4,
        goal: Goal::Cases(
            bv.iter()
                .map(|&s| {
                    let marked: Vec<String> = (0..8usize)
                        .filter(|x| (x & s).count_ones() % 2 == 1)
                        .map(|x| bits_of(x, 3))
                        .collect();
                    Case {
                        label: format!("secret {}", bits_of(s, 3)),
                        prep: String::new(),
                        slot: Some(format!("ORACLE [0,1,2] [3] b[{}]", marked.join(","))),
                        expect: Expect::Reads(
                            vec![0, 1, 2],
                            leak(bits_of(s, 3)),
                            Cmp::Exactly(1.0),
                        ),
                    }
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "The circuit is the same as Deutsch-Jozsa. Only the question changed.",
            "X [3], H [3], H [0,1,2], the oracle, H [0,1,2], MEASURE [0,1,2].",
        ],
    });

    // ---- 8. Grover's search
    v.push(Exercise {
        id: "8.1",
        title: "Grover search on 2 qubits",
        qubits: 3,
        goal: Goal::Cases(
            (0..4)
                .map(|k| Case {
                    label: format!("the secret is {}", bits_of(k, 2)),
                    prep: String::new(),
                    slot: Some(format!("ORACLE [0,1] [2] [{k}]")),
                    expect: Expect::Reads(vec![0, 1], leak(bits_of(k, 2)), Cmp::AtLeast(0.99)),
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "Set up: answer qubit 2 in |->, inputs 0 and 1 in an even superposition. After the oracle comes the diffuser.",
            "The diffuser flips the sign of |00> in the H basis: H on the inputs, X on the inputs, a controlled Z (H [1], X [0] [1], H [1]), X on the inputs, H on the inputs.",
        ],
    });
    v.push(Exercise {
        id: "8.2",
        title: "Grover search on 3 qubits",
        qubits: 4,
        goal: Goal::Cases(
            [0usize, 3, 5, 6]
                .iter()
                .map(|&k| Case {
                    label: format!("the secret is {}", bits_of(k, 3)),
                    prep: String::new(),
                    slot: Some(format!("    ORACLE [0,1,2] [3] [{k}]")),
                    expect: Expect::Reads(vec![0, 1, 2], leak(bits_of(k, 3)), Cmp::AtLeast(0.9)),
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "With 8 answers, Grover needs 2 rounds of oracle + diffuser (about pi/4 * sqrt(8)). The starter loop already repeats twice.",
            "The 3-qubit diffuser: H [0,1,2], X [0,1,2], H [2], X [0,1] [2], H [2], X [0,1,2], H [0,1,2].",
        ],
    });

    // ---- 9. The quantum Fourier transform
    v.push(Exercise {
        id: "9.1",
        title: "QFT on 2 qubits",
        qubits: 2,
        goal: Goal::Unitary(qft(2)),
        rules: Rules::default(),
        hints: &[
            "H on qubit 0, a controlled phase of pi/2 from qubit 1 onto qubit 0, H on qubit 1, then swap the two qubits.",
            "H [0], P(pi/2) [1] [0], H [1], SWAP [] [0,1].",
        ],
    });
    v.push(Exercise {
        id: "9.2",
        title: "QFT on 3 qubits",
        qubits: 3,
        goal: Goal::Unitary(qft(3)),
        rules: Rules::default(),
        hints: &[
            "Each qubit gets an H, then a controlled phase from every qubit below it: pi/2 from the next one, pi/4 from the one after.",
            "Finish by reversing the order of the qubits: SWAP [] [0,2].",
        ],
    });
    v.push(Exercise {
        id: "9.3",
        title: "Phase estimation",
        qubits: 4,
        goal: Goal::Cases(
            [1usize, 3, 5, 6]
                .iter()
                .map(|&k| Case {
                    label: format!("phase = {k}/8 of a turn"),
                    prep: String::new(),
                    slot: Some(format!("DEFINE PHI = 2*pi*{k}/8")),
                    expect: Expect::Reads(vec![0, 1, 2], leak(bits_of(k, 3)), Cmp::AtLeast(0.99)),
                })
                .collect(),
        ),
        rules: Rules::default(),
        hints: &[
            "Qubit 3 must be |1> (P(PHI) only acts on |1>). Counting qubits 0, 1, 2 start in |+>.",
            "Qubit 2 controls P(PHI), qubit 1 controls P(2*PHI), qubit 0 controls P(4*PHI). Then undo the QFT on qubits 0 to 2.",
            "The inverse QFT is the QFT backwards with every phase negated: SWAP [] [0,2], H [2], P(-pi/2) [2] [1], H [1], P(-pi/4) [2] [0], P(-pi/2) [1] [0], H [0].",
        ],
    });

    // ---- 10. Noise and error correction
    let code_cases = |errors: [&str; 4]| -> Goal {
        let mut cases = Vec::new();
        for (label, prep) in PREPS {
            for e in errors {
                cases.push(Case {
                    label: format!("message {label}, error: {e}"),
                    prep: prep.to_string(),
                    slot: Some(e.to_string()),
                    expect: Expect::Qubit(0, qubit_from(prep)),
                });
            }
        }
        Goal::Cases(cases)
    };
    v.push(Exercise {
        id: "10.1",
        title: "The bit-flip code",
        qubits: 3,
        goal: code_cases(["I [0]", "X [0]", "X [1]", "X [2]"]),
        rules: Rules::default(),
        hints: &[
            "Encode: copy qubit 0 onto qubits 1 and 2 with CNOTs. Decode: the same CNOTs again.",
            "After decoding, qubits 1 and 2 are both 1 exactly when qubit 0 was flipped. Fix it with a Toffoli: X [1,2] [0].",
        ],
    });
    v.push(Exercise {
        id: "10.2",
        title: "The phase-flip code",
        qubits: 3,
        goal: code_cases(["I [0]", "Z [0]", "Z [1]", "Z [2]"]),
        rules: Rules::default(),
        hints: &[
            "H turns a Z error into an X error. Encode like the bit-flip code, then H all three qubits.",
            "Decode: H on all three, the two CNOTs, then the Toffoli X [1,2] [0].",
        ],
    });

    // ---- 11. VQE
    v.push(Exercise {
        id: "11.1",
        title: "VQE: two magnets that want to agree",
        qubits: 2,
        goal: Goal::Vqe("-X0 X1 - Z0 Z1", 1e-4),
        rules: Rules::default(),
        hints: &[
            "The lowest energy, -2, needs the two qubits entangled. One knob per qubit with no CNOT can only reach -1.",
            "Ry(@) [0], then X [0] [1].",
        ],
    });
    v.push(Exercise {
        id: "11.2",
        title: "VQE: the hydrogen molecule",
        qubits: 2,
        goal: Goal::Vqe(
            "-1.052373245772859 + 0.39793742484318045*Z0 - 0.39793742484318045*Z1 - 0.01128010425623538*Z0 Z1 + 0.18093119978423156*X0 X1",
            1.6e-3,
        ),
        rules: Rules::default(),
        hints: &[
            "Chemical accuracy is 1.6e-3 Hartree. The ground state mixes |01> and |10> with real amplitudes.",
            "A layer of Ry(@) on each qubit, a CNOT, and another layer of Ry(@) reaches it.",
        ],
    });
    v.push(Exercise {
        id: "11.3",
        title: "VQE: a chain of three magnets in a field",
        qubits: 3,
        goal: Goal::Vqe("-Z0 Z1 - Z1 Z2 - 0.5*X0 - 0.5*X1 - 0.5*X2", 1e-3),
        rules: Rules::default(),
        hints: &[
            "One layer (Ry knobs, then CNOTs) is not enough here. Repeat the layer.",
            "Ry(@) on each qubit, X [0] [1], X [1] [2], then Ry(@) on each qubit again, and once more if needed.",
        ],
    });

    // ---- 12. Chips and SWAPs
    v.push(Exercise {
        id: "12.1",
        title: "A star on a line",
        qubits: 4,
        goal: Goal::Mapping {
            chip: "line 4",
            gates: "H [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n",
            best: 1,
        },
        rules: Rules::default(),
        hints: &[
            "The qubit that talks to everyone should sit where it has two neighbours.",
            "Put qubit 0 on chip qubit 1, with qubit 1 on one side of it: MAP 0->1, 1->0.",
        ],
    });
    v.push(Exercise {
        id: "12.2",
        title: "A ring on a grid",
        qubits: 6,
        goal: Goal::Mapping {
            chip: "grid 2x3",
            gates: "H [0]\nX [0] [3]\nX [3] [1]\nX [1] [4]\nX [4] [0]\nX [1] [2]\nX [2] [5]\n",
            best: 0,
        },
        rules: Rules::default(),
        hints: &["Draw which pairs of qubits share a gate: there is a square (0, 3, 1, 4) with a tail 1-2-5.", "The square 0-3-1-4 fits on four chip qubits of two neighbouring columns; 2 goes next to 1, and 5 next to 2."],
    });
    v.push(Exercise {
        id: "12.3",
        title: "Five in a row",
        qubits: 5,
        goal: Goal::Mapping {
            chip: "line 5",
            gates: "H [0,2]\nX [0] [4]\nX [2] [1]\nX [4] [3]\nX [0] [2]\nX [3] [1]\n",
            best: 2,
        },
        rules: Rules::default(),
        hints: &["The order of the gates matters: a SWAP moves a qubit, and it stays there for the later gates.", "Start by trying to put qubit 2 on one end of the line."],
    });
    v.push(Exercise {
        id: "12.4",
        title: "The T-shaped chip",
        qubits: 5,
        goal: Goal::Mapping {
            chip: "links 0-1, 1-2, 1-3, 3-4",
            gates: "H [0]\nX [0] [2]\nX [0] [4]\nX [2] [4]\nX [1] [0]\nX [3] [0]\n",
            best: 1,
        },
        rules: Rules::default(),
        hints: &["Qubit 0 takes part in the most gates: which chip qubit has the most neighbours?", "Try qubit 0 somewhere other than the middle of the T too: the SWAPs move it where it is needed later."],
    });
    v
}

// ---- Running a circuit ---------------------------------------------------------------------------

/// Runs the whole circuit from `init`, with measurements drawn from `seed`.
fn simulate(circuit: &Circuit, init: State, seed: u64) -> State {
    let mut s = Session {
        circuit,
        state: init,
        step: 0,
        history: std::collections::VecDeque::new(),
        out: String::new(),
        rng: Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
        java_rng: JavaRandom::new(42),
        noise_rng: JavaRandom::new(42),
        meas: Outcomes::default(),
        passes: 0,
        err: String::new(),
        closed: false,
        shot_seed: super::NOISY_SHOTS_SEED,
        quiet: true,
        replay: None,
        clock: None,
        dry: false,
        hit: false,
    };
    while s.step < s.total() {
        s.step_forward();
    }
    s.state
}

fn walk<'a>(ops: &'a [Op], f: &mut dyn FnMut(&'a Op)) {
    for op in ops {
        if let Some(c) = &op.cond {
            walk(&c.body, f);
        }
        f(op);
    }
}

fn is_gate(op: &Op) -> bool {
    op.info.is_none() && op.cond.is_none() && !op.measure && !super::is_loop_control_gate(&op.gate)
}

fn gate_name(op: &Op) -> &str {
    op.gate.split('(').next().unwrap_or(&op.gate).trim()
}

fn measures(circuit: &Circuit) -> bool {
    let mut m = false;
    walk(&circuit.ops, &mut |op| m |= op.measure);
    m
}

fn highest_qubit(circuit: &Circuit) -> Option<usize> {
    let mut hi = None;
    walk(&circuit.ops, &mut |op| {
        for &q in op.controls.iter().chain(&op.targets) {
            hi = Some(hi.map_or(q, |h: usize| h.max(q)));
        }
    });
    hi
}

fn overlap(a: &[C], b: &[C]) -> C {
    a.iter()
        .zip(b)
        .fold(C::ZERO, |acc, (x, y)| acc.add(c(x.re, -x.im).mul(*y)))
}

fn ket(i: usize, n: usize) -> String {
    format!("|{}\u{27e9}", bits_of(i, n))
}

/// The state as CLIQ prints it: one line per basis state with a non-zero amplitude.
fn show_state(v: &[C], n: usize) -> String {
    let mut s = String::new();
    let mut shown = 0;
    for (i, a) in v.iter().enumerate() {
        if a.mag2() > 1e-10 {
            shown += 1;
            if shown > 12 {
                s.push_str("      ...\n");
                break;
            }
            let _ = writeln!(
                s,
                "      {} : {} (P = {:.4})",
                ket(i, n),
                a.show(),
                a.mag2()
            );
        }
    }
    if s.is_empty() {
        s.push_str("      (all zero)\n");
    }
    s
}

/// Turns `v` by the global phase that brings it closest to `target`, so the two print alike.
fn align(v: &[C], target: &[C]) -> Vec<C> {
    let o = overlap(v, target);
    let m = o.mag2().sqrt();
    if m < 1e-12 {
        return v.to_vec();
    }
    let p = c(o.re / m, o.im / m);
    v.iter().map(|a| a.mul(p)).collect()
}

fn probs_match(a: &[C], b: &[C]) -> bool {
    a.iter()
        .zip(b)
        .all(|(x, y)| (x.mag2() - y.mag2()).abs() < 1e-6)
}

fn reads(v: &[C], n: usize, qubits: &[usize], bits: &str) -> f64 {
    let want: Vec<bool> = bits.chars().map(|ch| ch == '1').collect();
    v.iter()
        .enumerate()
        .filter(|(i, _)| {
            qubits
                .iter()
                .zip(&want)
                .all(|(&q, &w)| (i >> (n - 1 - q) & 1 == 1) == w)
        })
        .map(|(_, a)| a.mag2())
        .sum()
}

// ---- Grading -------------------------------------------------------------------------------------

/// Why the circuit does not pass yet, as lines for the reader.
type Verdict = Result<String, String>;

fn check_rules(ex: &Exercise, circuit: &Circuit) -> Result<(), String> {
    let mut problems = Vec::new();
    walk(&circuit.ops, &mut |op| {
        if !is_gate(op) {
            return;
        }
        let name = gate_name(op);
        let line = op.line;
        if let Some(only) = ex.rules.only
            && !only.contains(&name)
        {
            problems.push(format!(
                "Line {line} uses {name}, but this exercise allows only: {}.",
                only.join(", ")
            ));
        }
        if ex.rules.banned.contains(&name) {
            problems.push(format!(
                "Line {line} uses {name}, which this exercise does not allow."
            ));
        }
        if let Some((a, b)) = ex.rules.apart {
            let qs: Vec<usize> = op.controls.iter().chain(&op.targets).copied().collect();
            if qs.contains(&a) && qs.contains(&b) {
                problems.push(format!(
                    "Line {line} connects qubits {a} and {b} directly. They are far apart in this story: only measurement results may travel between them."
                ));
            }
        }
    });
    if ex.rules.measure && !measures(circuit) {
        problems.push("This exercise needs a MEASURE.".into());
    }
    problems.dedup();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n  "))
    }
}

fn swap_slot(src: &str, with: &str) -> Option<String> {
    let mut found = false;
    let out: Vec<String> = src
        .lines()
        .map(|l| {
            if l.contains(SLOT) {
                found = true;
                with.to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    found.then(|| out.join("\n") + "\n")
}

fn grade_cases(ex: &Exercise, src: &str, cases: &[Case]) -> Verdict {
    let n = ex.qubits;
    for case in cases {
        let text = match &case.slot {
            Some(line) => swap_slot(src, line).ok_or_else(|| {
                format!(
                    "The line marked '# <- {SLOT}' is missing. Put it back as in the starter file: the checker swaps its own tests in there."
                )
            })?,
            None => src.to_string(),
        };
        let circuit = parse_circuit(&text).ok_or_else(|| {
            format!(
                "With the test line swapped in ({}), the circuit no longer reads.",
                case.label
            )
        })?;
        // under NOISE SWAP or LINK the run is the routed one
        let circuit = super::route::with_swap_noise(circuit, &super::route::Ask::default())?;
        let init = if case.prep.is_empty() {
            State::zero(n)
        } else {
            let prep = parse_circuit(&case.prep).expect("checker prep parses");
            simulate(&prep, State::zero(n), 1)
        };
        let random = measures(&circuit) || circuit.noise.any();
        let seeds = if random { SEEDS } else { 1 };
        let when = if case.label.is_empty() {
            String::new()
        } else {
            format!("Test: {}\n  ", case.label)
        };
        let mut avg = vec![0.0; 1 << n];
        let mut hit = 0.0;
        for seed in 1..=seeds {
            let out = simulate(&circuit, init.clone(), seed).amps;
            match &case.expect {
                Expect::State(want) => {
                    if overlap(want, &out).mag2() < 1.0 - TOL {
                        let mut msg = format!(
                            "{when}Expected the state:\n{}  Your circuit gives:\n{}",
                            show_state(want, n),
                            show_state(&align(&out, want), n)
                        );
                        if probs_match(want, &out) {
                            msg.push_str(
                                "  The chances are right, but the phases (signs or i's) are not.",
                            );
                        } else if random {
                            msg.push_str(
                                "  (This was one run: your circuit measures, so runs differ.)",
                            );
                        }
                        return Err(msg);
                    }
                }
                Expect::Qubit(q, want) => {
                    let bit = 1 << (n - 1 - q);
                    let (mut r00, mut r11, mut r01) = (0.0, 0.0, C::ZERO);
                    for (i, a) in out.iter().enumerate() {
                        if i & bit == 0 {
                            r00 += a.mag2();
                            let b = out[i | bit];
                            r01 = r01.add(a.mul(c(b.re, -b.im)));
                        } else {
                            r11 += a.mag2();
                        }
                    }
                    // <w| rho |w>
                    let (w0, w1) = (want[0], want[1]);
                    let f = w0.mag2() * r00
                        + w1.mag2() * r11
                        + 2.0 * (c(w0.re, -w0.im).mul(r01).mul(w1)).re;
                    if f < 1.0 - TOL {
                        let mut msg = format!(
                            "{when}Qubit {q} should end as {} |0> + {} |1>, ",
                            w0.show(),
                            w1.show()
                        );
                        let p1 = r11;
                        let pure = r00 * r11 - r01.mag2() < 1e-9;
                        if pure {
                            if (p1 - w1.mag2()).abs() < 1e-6 {
                                msg.push_str("but a phase is off: its chances are right, its signs or i's are not.");
                            } else {
                                let _ = write!(
                                    msg,
                                    "but its chance of reading 1 is {p1:.4} instead of {:.4}.",
                                    w1.mag2()
                                );
                            }
                        } else {
                            msg.push_str(
                                "but it is still entangled with the other qubits, so it has no state of its own yet.",
                            );
                        }
                        if random {
                            let _ = write!(
                                msg,
                                "\n  (Seen on run {seed} of {seeds}: your circuit measures, so runs differ.)"
                            );
                        }
                        return Err(msg);
                    }
                }
                Expect::Reads(qs, bits, _) => hit += reads(&out, n, qs, bits),
                Expect::Probs(..) => {
                    for (s, a) in avg.iter_mut().zip(&out) {
                        *s += a.mag2();
                    }
                }
            }
        }
        let runs = seeds as f64;
        match &case.expect {
            Expect::Reads(qs, bits, cmp) => {
                let p = hit / runs;
                let ok = match cmp {
                    Cmp::Exactly(x) => (p - x).abs() < 1e-6,
                    Cmp::AtLeast(x) => p >= *x,
                };
                if !ok {
                    let list: Vec<String> = qs.iter().map(ToString::to_string).collect();
                    let want = match cmp {
                        Cmp::Exactly(x) if *x == 1.0 => "always".to_string(),
                        Cmp::Exactly(x) if *x == 0.0 => "never".to_string(),
                        Cmp::Exactly(x) => format!("with chance {x}"),
                        Cmp::AtLeast(x) => format!("with chance at least {x}"),
                    };
                    return Err(format!(
                        "{when}Qubits [{}] should read {bits} {want}, but they read it with chance {p:.4}.",
                        list.join(",")
                    ));
                }
            }
            Expect::Probs(want, tol) => {
                let bad = want
                    .iter()
                    .zip(&avg)
                    .any(|(w, s)| (w - s / runs).abs() > *tol);
                if bad {
                    let mut msg = format!("{when}The chances of each result should be:\n");
                    for (i, (w, s)) in want.iter().zip(&avg).enumerate() {
                        let _ = writeln!(
                            msg,
                            "      {} : want {w:.3}, yours {:.3}",
                            ket(i, n),
                            s / runs
                        );
                    }
                    return Err(msg.trim_end().to_string());
                }
            }
            _ => {}
        }
    }
    let n = cases.len();
    Ok(if n > 1 {
        format!("{n} tests")
    } else {
        String::new()
    })
}

fn grade_unitary(ex: &Exercise, circuit: &Circuit, want: &[C]) -> Verdict {
    let n = ex.qubits;
    let d = 1usize << n;
    if measures(circuit) {
        return Err("This exercise builds a gate, so the circuit should not measure.".into());
    }
    let mut got = vec![C::ZERO; d * d];
    for col in 0..d {
        let mut init = State::zero(n);
        init.amps = basis(n, col);
        let out = simulate(circuit, init, 1).amps;
        for (r, a) in out.into_iter().enumerate() {
            got[r * d + col] = a;
        }
    }
    let tr = overlap(want, &got);
    if tr.mag2().sqrt() / d as f64 > 1.0 - TOL {
        return Ok(format!("checked on all {d} inputs"));
    }
    // Show the first input where it goes wrong (up to the best global phase).
    let col_of = |m: &[C], col: usize| (0..d).map(|r| m[r * d + col]).collect::<Vec<C>>();
    let p = {
        let m = tr.mag2().sqrt();
        if m < 1e-12 {
            C::ONE
        } else {
            c(tr.re / m, tr.im / m)
        }
    };
    for col in 0..d {
        let w = col_of(want, col);
        let g: Vec<C> = col_of(&got, col).iter().map(|a| a.mul(p)).collect();
        if w.iter()
            .zip(&g)
            .any(|(x, y)| (x.re - y.re).abs() + (x.im - y.im).abs() > 1e-5)
        {
            let mut msg = format!(
                "Starting from {}, the gate should give:\n{}  Your circuit gives:\n{}",
                ket(col, n),
                show_state(&w, n),
                show_state(&align(&col_of(&got, col), &w), n)
            );
            if probs_match(&w, &g) {
                msg.push_str("  The chances are right, but the phases (signs or i's) are not.");
            }
            return Err(msg);
        }
    }
    Err("The gate is not quite right.".into())
}

fn grade_vqe(src: &str, ham: &str, tol: f64) -> Verdict {
    match vqe::reach(src, ham) {
        Err(None) => Err(String::new()),
        Err(Some(msg)) => Err(msg),
        Ok((energy, ground, final_circuit)) => {
            let ground = ground.expect("small exercise");
            let gap = energy - ground;
            if gap <= tol {
                Ok(format!(
                    "VQE reached {energy:.6}; the lowest possible is {ground:.6}.\n  Your circuit with the best knob values: {}",
                    final_circuit.replace('\n', "; ")
                ))
            } else {
                Err(format!(
                    "VQE reached {energy:.6} with your circuit, but the lowest possible energy is {ground:.6} (off by {gap:.2e}; the goal is within {tol:.1e}).\n  Your circuit cannot reach the lowest state yet: it needs more knobs or more entangling gates."
                ))
            }
        }
    }
}

/// A mapping puzzle: only the `MAP` line is the reader's.
fn grade_mapping(src: &str, chip: &str, gates: &str, best: usize) -> Verdict {
    let Some(circuit) = parse_circuit(src) else {
        return Err(String::new());
    };
    let want = Chip::parse(chip).expect("puzzle chip parses").name;
    if circuit.design.chip.as_ref().is_none_or(|c| c.name != want) {
        return Err(format!(
            "Keep the line 'CHIP {chip}' as in the starter file."
        ));
    }
    let written = |c: &Circuit| -> Vec<(String, Vec<usize>, Vec<usize>)> {
        c.ops
            .iter()
            .map(|o| (o.gate.clone(), o.controls.clone(), o.targets.clone()))
            .collect()
    };
    let asked = parse_circuit(gates).expect("puzzle gates parse");
    if written(&circuit) != written(&asked) {
        return Err(
            "Change only the MAP line: the gates must stay as in the starter file.".to_string(),
        );
    }
    // a partial MAP would let CLIQ's suggestion finish the puzzle
    let named = circuit.design.pins.as_ref().map_or(0, Vec::len);
    if named < circuit.qubits {
        return Err(format!(
            "Your MAP line must place every qubit: it names {named} of {}. For example MAP 0->1, 1->0, 2->2 and so on.",
            circuit.qubits
        ));
    }
    let placed = route::resolve(&circuit, &route::Ask::default())?
        .ok_or_else(|| "The circuit has no chip.".to_string())?;
    let swaps = route::measure(&circuit, &placed)?.swaps;
    let plural = |n: usize| format!("{n} SWAP{}", if n == 1 { "" } else { "s" });
    if swaps > best {
        return Err(format!(
            "Your mapping needs {}; it can be done with {}. 'cliq map' on your file shows where they happen.",
            plural(swaps),
            best
        ));
    }
    Ok(format!("{}, the fewest possible", plural(swaps)))
}

fn exercise_id(src: &str) -> Option<String> {
    src.lines().find_map(|l| {
        let l = l.trim().strip_prefix('#')?.trim();
        let (k, v) = l.split_once(':')?;
        k.trim()
            .eq_ignore_ascii_case("exercise")
            .then(|| v.split_whitespace().next().unwrap_or("").to_string())
    })
}

fn say(color: &str, text: &str) {
    println!("{}", paint(color, text));
}

pub(super) fn run(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let all = exercises();
    if args.iter().any(|a| a == "--list") {
        for ex in &all {
            println!("  {:<5} {}", ex.id, ex.title);
        }
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") || args.is_empty() {
        print!("{USAGE}");
        return if args.is_empty() {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        };
    }
    let mut file = None;
    let mut hint = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--hint" {
            hint = it.next().and_then(|v| v.parse::<usize>().ok());
            if hint.is_none() {
                return super::fail("Error: --hint needs a number, for example --hint 2");
            }
        } else if a.starts_with('-') {
            return super::fail(&format!(
                "Error: Unknown option '{a}' (see cliq check --help)"
            ));
        } else {
            file = Some(a.clone());
        }
    }
    let Some(file) = file else {
        print!("{USAGE}");
        return ExitCode::from(1);
    };
    let _folder = route::Folder::of(&file);
    let src = match std::fs::read(&file) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => return super::fail(&format!("Error: cannot read {file}: {e}")),
    };
    // the exercise's `NOISE FROM` files are beside it
    let _files = super::noise::Files::beside(&file).enter();
    let Some(id) = exercise_id(&src) else {
        return super::fail(
            "Error: this file does not say which exercise it is. Add a line like '# exercise: 2.1' (the starter files have one).",
        );
    };
    let Some(ex) = all.iter().find(|e| e.id == id) else {
        return super::fail(&format!(
            "Error: there is no exercise {id} (see cliq check --list)"
        ));
    };
    if let Some(k) = hint {
        return match ex.hints.get(k.wrapping_sub(1)) {
            Some(h) => {
                println!("{}", info(&format!("Exercise {}: {}", ex.id, ex.title)));
                println!("Hint {k} of {}: {h}", ex.hints.len());
                ExitCode::SUCCESS
            }
            None => super::fail(&format!(
                "Error: exercise {} has {} hints",
                ex.id,
                ex.hints.len()
            )),
        };
    }
    println!("{}", info(&format!("Exercise {}: {}", ex.id, ex.title)));
    let verdict = grade(ex, &src);
    match verdict {
        Ok(note) => {
            match note.split_once('\n') {
                None if note.is_empty() => say(GREEN, "\u{2713} Passed"),
                None => say(GREEN, &format!("\u{2713} Passed ({note})")),
                Some((first, rest)) => {
                    say(GREEN, "\u{2713} Passed");
                    println!("  {first}\n{rest}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(why) if why.is_empty() => report_parse_failure(),
        Err(why) => {
            say(RED, "\u{2717} Not yet.");
            println!("  {}", why.trim_end());
            if let Some(h) = ex.hints.first() {
                println!(
                    "{}",
                    paint(YELLOW, &format!("Hint 1 of {}: {h}", ex.hints.len()))
                );
                if ex.hints.len() > 1 {
                    println!("  (cliq check {file} --hint 2 for the next one)");
                }
            }
            ExitCode::from(1)
        }
    }
}

/// What the browser version of the guide book shows for an exercise.
pub struct Report {
    pub id: &'static str,
    pub title: &'static str,
    pub passed: bool,
    /// Why it does not pass yet, or a note about what was checked (may be empty).
    pub message: String,
    pub hints: Vec<&'static str>,
}

/// Grades source text the way `cliq check FILE` grades a file, without printing.
pub(super) fn report(src: &str) -> Result<Report, String> {
    let id = exercise_id(src).ok_or(
        "This circuit does not say which exercise it is. Keep the line '# exercise: ...' at the top.",
    )?;
    let ex = exercises()
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("There is no exercise {id}."))?;
    let (passed, message) = match grade(&ex, src) {
        Ok(note) => (true, note),
        Err(why) if why.is_empty() => (
            false,
            super::api::diagnose(src)
                .0
                .unwrap_or_else(|| "The circuit does not read.".into()),
        ),
        Err(why) => (false, why.trim_end().to_string()),
    };
    Ok(Report {
        id: ex.id,
        title: ex.title,
        passed,
        message,
        hints: ex.hints.to_vec(),
    })
}

/// `Err("")` means the circuit did not parse and the parser has the message.
fn grade(ex: &Exercise, src: &str) -> Verdict {
    if let Goal::Vqe(ham, tol) = &ex.goal {
        return grade_vqe(src, ham, *tol);
    }
    if unflagged_parameters(src) {
        return Err("This exercise has no @ knobs: write every angle as a number.".into());
    }
    if let Goal::Mapping { chip, gates, best } = ex.goal {
        return grade_mapping(src, chip, gates, best);
    }
    let Some(circuit) = parse_circuit(src) else {
        return Err(String::new());
    };
    if !circuit.warnings.is_empty() {
        eprint!("{}", circuit.warnings);
    }
    let mut gates = 0;
    walk(&circuit.ops, &mut |op| gates += usize::from(is_gate(op)));
    if gates == 0
        && !measures(&circuit)
        && !matches!(ex.goal, Goal::Cases(ref c) if c.iter().any(|c| c.slot.is_some()))
    {
        return Err(
            "The circuit has no gates yet. Write your answer below the comments in the file."
                .into(),
        );
    }
    if let Some(q) = highest_qubit(&circuit).filter(|&q| q >= ex.qubits) {
        return Err(format!(
            "This exercise uses qubits 0 to {}, but your circuit touches qubit {q}.",
            ex.qubits - 1
        ));
    }
    check_rules(ex, &circuit)?;
    match &ex.goal {
        Goal::Unitary(m) => grade_unitary(ex, &circuit, m),
        Goal::Cases(cases) => grade_cases(ex, src, cases),
        Goal::Vqe(..) | Goal::Mapping { .. } => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../book")
    }

    fn files(dir: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let root = book().join(dir);
        let Ok(chapters) = std::fs::read_dir(&root) else {
            return out;
        };
        for ch in chapters.flatten() {
            for f in std::fs::read_dir(ch.path()).unwrap().flatten() {
                let p = f.path();
                if p.extension().is_some_and(|e| e == "cliq") {
                    out.push((
                        p.display().to_string(),
                        std::fs::read_to_string(&p).unwrap(),
                    ));
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn every_exercise_has_a_starter_and_a_solution_that_passes() {
        let all = exercises();
        let solutions = files("solutions");
        let starters = files("exercises");
        if solutions.is_empty() {
            return; // the crate built on its own, without the book next to it
        }
        for ex in &all {
            let sol = solutions
                .iter()
                .find(|(_, s)| exercise_id(s).as_deref() == Some(ex.id))
                .unwrap_or_else(|| panic!("no solution for {}", ex.id));
            let v = grade(ex, &sol.1);
            assert!(v.is_ok(), "solution {} fails: {:?}", sol.0, v);
            let st = starters
                .iter()
                .find(|(_, s)| exercise_id(s).as_deref() == Some(ex.id))
                .unwrap_or_else(|| panic!("no starter for {}", ex.id));
            assert!(grade(ex, &st.1).is_err(), "starter {} already passes", st.0);
        }
        assert_eq!(solutions.len(), all.len());
        assert_eq!(starters.len(), all.len());
    }

    /// Every mapping of every puzzle: none does better than the optimum it asks for.
    #[test]
    fn mapping_puzzles_ask_for_the_fewest_swaps() {
        fn each(chosen: &mut Vec<usize>, n: usize, chip: usize, f: &mut impl FnMut(&[usize])) {
            if chosen.len() == n {
                return f(chosen);
            }
            for p in 0..chip {
                if !chosen.contains(&p) {
                    chosen.push(p);
                    each(chosen, n, chip, f);
                    chosen.pop();
                }
            }
        }
        let mut puzzles = 0;
        for ex in exercises() {
            let Goal::Mapping { chip, gates, best } = ex.goal else {
                continue;
            };
            puzzles += 1;
            let circuit = parse_circuit(&format!("CHIP {chip}\n{gates}")).expect("parses");
            let size = Chip::parse(chip).expect("parses").n;
            let mut fewest = usize::MAX;
            each(&mut Vec::new(), circuit.qubits, size, &mut |at| {
                let ask = route::Ask {
                    chip: None,
                    map: Some(route::Pins::All(at.to_vec())),
                    ..Default::default()
                };
                let on = route::resolve(&circuit, &ask).unwrap().unwrap();
                fewest = fewest.min(route::measure(&circuit, &on).unwrap().swaps);
            });
            assert_eq!(fewest, best, "{}", ex.id);
        }
        assert_eq!(puzzles, 4);
    }

    #[test]
    fn hints_and_ids_are_unique() {
        let all = exercises();
        for (i, a) in all.iter().enumerate() {
            assert!(!a.hints.is_empty(), "{} has no hints", a.id);
            assert!(all[i + 1..].iter().all(|b| b.id != a.id), "{} twice", a.id);
        }
    }

    #[test]
    fn wrong_answers_are_caught() {
        let all = exercises();
        let get = |id: &str| all.iter().find(|e| e.id == id).unwrap();
        // a Bell pair with the wrong sign
        let v = grade(get("5.1"), "# exercise: 5.1\nX [0]\nH [0]\nX [0] [1]\n");
        assert!(v.unwrap_err().contains("phases"));
        // CNOT is not SWAP
        assert!(grade(get("5.4"), "# exercise: 5.4\nX [0] [1]\n").is_err());
        // teleporting with a SWAP is not allowed
        assert!(grade(get("6.1"), "# exercise: 6.1\nSWAP [] [0,2]\nMEASURE [0]\n").is_err());
        // a mapping puzzle: the MAP line is all that may change
        let star = "# exercise: 12.1\nCHIP line 4\nMAP 0->1, 1->0, 2->2, 3->3\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n";
        assert!(grade(get("12.1"), star).is_ok());
        let cheat = star.replace("X [0] [2]\n", "");
        assert!(
            grade(get("12.1"), &cheat)
                .unwrap_err()
                .contains("only the MAP")
        );
        let chip = star.replace("line 4", "full 4");
        assert!(
            grade(get("12.1"), &chip)
                .unwrap_err()
                .contains("CHIP line 4")
        );
        let none = star.replace("MAP 0->1, 1->0, 2->2, 3->3\n", "");
        assert!(
            grade(get("12.1"), &none)
                .unwrap_err()
                .contains("every qubit")
        );
        // CLIQ's suggestion must not finish a half-written answer
        let half = star.replace("MAP 0->1, 1->0, 2->2, 3->3", "MAP 0->1");
        assert!(
            grade(get("12.1"), &half)
                .unwrap_err()
                .contains("every qubit")
        );
        // no entanglement: VQE stops at -1
        let v = grade(get("11.1"), "# exercise: 11.1\nRy(@) [0]\nRy(@) [1]\n");
        assert!(v.unwrap_err().contains("cannot reach"));
    }
}
