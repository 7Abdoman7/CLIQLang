# Graph Report - CLIQ  (2026-12-19)

## Corpus Check
- 189 files · ~271,865 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 187 file(s) not represented in the graph (top: .cliq 125, .qasm 30, (none) 13)
- WARNING: 187 of 398 files seen (47%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 3807 nodes · 8305 edges · 236 communities (215 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 521 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4b156f05`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hardware.rs
- docs.rs
- native.rs
- super
- check.rs
- Decisions (ADRs)
- native/lsp.rs
- draw.rs
- vqe.rs
- with
- Op
- tools.rs
- ibm.rs
- parse_inner
- vscode/package.json
- Session<'_>
- with
- cmd.rs
- chem.rs
- json
- DESIGN.md
- braket.rs
- run.py
- vqe_extras_tests.rs
- hw/tests.rs
- config.rs
- Provider
- release.py
- .energy_and_gradient
- inspect.rs
- angle_tokens
- extension.js
- Mps
- sync.test.js
- numpy
- README.md
- backend_tests.rs
- C
- ionq.rs
- observe.rs
- Importer
- vqe_extras_reference.py
- price.rs
- Tableau
- CLIQ: a small language, statevector simulator and VQE runner for the command line
- optim.rs
- qasm.rs
- qasm/tests.rs
- with
- Rng
- compilerOptions
- python/src/lib.rs
- Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)
- web/package.json
- The CLIQ Walkthrough
- CLIQLang marketing site: plan
- npm-audit
- api.rs
- Cond
- Mat2
- Releasing CLIQ
- __init__.py
- contributes
- repository
- density.rs
- Optimizer
- Circuit
- Result
- compilerOptions
- CLIQLang Website
- CLIQ: a quantum circuit language and simulator for the command line
- WALKTHROUGH.md
- app.js
- stabilizer.rs
- components.json
- analyze
- fusion.rs
- http.rs
- .resolve
- backends.rs
- dependencies
- backends.py
- 6. The CLIQ prompt: every command
- to_cliq
- Call
- SplitText.tsx
- Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs
- CLIQ → Rust migration plan
- Rust migration plan: my-maven-project (Java)
- .expr_bp
- Groups and proposed decision
- VQE mode audit (Rust build)
- index.js
- server.test.js
- groups
- 1
- steps
- deploy
- M
- make_logo.py
- __init__.py
- 14. Finding the lowest energy: VQE mode
- publish
- with
- python.yml
- wheels
- with
- _call
- combos.rs
- button.tsx
- App.tsx
- 5. Entanglement
- 10. Noise and error correction
- Medium Priority Issues (Should Address)
- Code Review Report
- 19. Real quantum hardware
- backend_qiskit_check.py
- jobs
- par.rs
- 1. Qubits and the X gate
- 3. Phase and rotations
- 11. VQE: finding the lowest energy
- 2
- 3
- attributes
- 2. Superposition
- 4. Measurement
- 7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani
- High Priority Issues (Should Fix Soon)
- 17. Working with other tools: OpenQASM and JSON
- 3. Getting CLIQ onto your computer
- 7. The CLIQ language: gates
- CLIQ for VS Code
- ci.yml
- steps
- include
- classify
- Submitting CLIQ to JOSS, with a Zenodo DOI
- re
- Benchmarks: stabilizer and MPS backends
- 6. Teleportation and superdense coding
- 8. Grover's search
- 9. The quantum Fourier transform
- Appendix
- Future Enhancement Recommendations
- 16. Big projects: complete examples
- 18. Editors, Python, and the guide book
- cliq.tmLanguage.json
- matrix
- Scope
- .oxlintrc.json
- Learn quantum circuits with CLIQ
- Low Priority Issues (Nice to Have)
- Critical Issues (Must Fix Immediately)
- 8. Measuring, and making decisions
- captures
- include
- Blk
- Faster simulation: plan
- CLIQ for Python
- scripts
- tsconfig.json
- scripts.js
- attach
- Testing & Quality Assurance
- body
- 10. Names and recipes: DEFINE, MACRO, WITH
- 9. Loops
- wheels
- on
- Fallback breakdown (265 of 1531 recorded cases still go to the jar)
- Port map: my-maven-project
- React + TypeScript + Vite
- run
- jobs
- bitstring
- constant
- function
- logic-word
- number
- statement-keyword
- sdist
- steps
- VQE audit (Java original, before the Rust port)
- cliq
- build.sh
- backends.md
- install.md
- learn.md
- run.md
- write.md
- install-global.sh
- ATTESTATION_DRAFT.md
- DECISIONS_NEEDED.md
- GLOSSARY.md
- MAP.md
- rerecord.sh
- Ptr<T>
- cliq-lang
- steps
- tests/lsp.rs
- publish
- Changelog
- Z
- open-vsx
- marketplace
- with
- __init__.py
- Changelog
- scripts
- contact_links
- build-test-other-os
- ref_node_path
- prompt.rs
- package
- Quick start
- Performance Analysis
- format
- lower.rs
- pull_request_template.md
- env
- Flow
- CLAUDE.md
- release.sh script
- State
- HOp
- parametric
- measurement.rs
- vqe_extras.rs
- minimise_with
- z
- .op
- steps
- msrv
- playwright-firefox
- 4. Your first program

## God Nodes (most connected - your core abstractions)
1. `C` - 77 edges
2. `Decisions (ADRs)` - 64 edges
3. `Op` - 60 edges
4. `parse_circuit()` - 60 edges
5. `Rng` - 47 edges
6. `parse_inner()` - 44 edges
7. `Provider` - 43 edges
8. `Importer` - 39 edges
9. `session()` - 38 edges
10. `Session<'_>` - 36 edges

## Surprising Connections (you probably didn't know these)
- `Risk guide` --references--> `Result`  [INFERRED]
  docs/history/rust-migration-analysis.md → python/cliq/__init__.py
- `Main risks (from analysis)` --references--> `Result`  [INFERRED]
  docs/history/rust-migration-plan.md → python/cliq/__init__.py
- `Unreleased` --references--> `SimResult`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `Releasing CLIQ` --references--> `git()`  [INFERRED]
  RELEASING.md → scripts/release.py
- `0. Ground truth: what exists today` --references--> `SplitText()`  [INFERRED]
  docs/website-plan.md → web/src/components/SplitText.tsx

## Import Cycles
- 2-file cycle: `my-maven-project/rust/app/src/native/optim.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native/optim.rs`

## Communities (236 total, 21 thin omitted)

### Community 0 - "hardware.rs"
Cohesion: 0.11
Nodes (61): a_failed_job_reports_its_reason_and_exits_nonzero(), a_paid_device_is_refused_at_the_prompt_without_yes_and_sent_with_it(), a_real_run_without_confirmation_is_refused_and_sends_nothing(), a_rejected_key_is_explained_without_echoing_it(), a_submit_is_never_retried(), an_unreachable_server_is_a_clear_error(), answering_no_at_the_prompt_sends_nothing(), bad_arguments_are_explained() (+53 more)

### Community 1 - "docs.rs"
Cohesion: 0.17
Nodes (23): anchors(), Block, cliq(), cliq_code_blocks_in_the_docs_run(), cliq_src(), every_example_file_runs_and_every_error_example_complains(), files_in(), fill_knobs() (+15 more)

### Community 2 - "native.rs"
Cohesion: 0.04
Nodes (71): angle_result(), angles(), arith_atom(), arith_product(), arith_sum(), ascii_outside_comments(), assert_amps(), BRIGHT_BLUE (+63 more)

### Community 3 - "super"
Cohesion: 0.06
Nodes (44): dealloc(), diagnose(), esc(), input(), list(), MAX_QUBITS, MAX_STATES, num() (+36 more)

### Community 4 - "check.rs"
Cohesion: 0.09
Nodes (59): align(), basis(), bits_of(), book(), c(), Case, check_rules(), Cmp (+51 more)

### Community 5 - "Decisions (ADRs)"
Cohesion: 0.03
Nodes (64): ADR-001: Scope, ADR-002: Web API, ADR-003: Equivalence bar, ADR-004: Precision, ADR-005: Randomness, ADR-006: REPL, ADR-007: Numerics, ADR-008: Checkpoints and cutover (+56 more)

### Community 6 - "native/lsp.rs"
Cohesion: 0.09
Nodes (51): at(), byte_of(), clean_file_has_no_diagnostics(), code_of(), completion(), completion_at_line_start_offers_gates_and_user_names(), completion_in_brackets_and_after_noise(), CONSTANTS (+43 more)

### Community 7 - "draw.rs"
Cohesion: 0.06
Nodes (49): a_matrix_named_swap_is_still_one_box(), a_matrix_on_several_qubits_is_one_box(), a_wide_gate_gets_a_segment_of_its_own(), block_and_loop_labels_are_written_out(), Builder, Cell, Col, color_from() (+41 more)

### Community 8 - "vqe.rs"
Cohesion: 0.09
Nodes (44): adjoint_gradient_matches_finite_differences_and_parameter_shift(), BRIGHT_GREEN, build_ansatz(), dagger(), energy_is_variational_and_normalised(), knob_names_are_split_from_expressions(), finish(), fixed_matrix() (+36 more)

### Community 9 - "with"
Cohesion: 0.22
Nodes (9): with, components, key, name, node-version, path, targets, toolchain (+1 more)

### Community 10 - "Op"
Cohesion: 0.11
Nodes (25): exec(), Circuit, CondOp, exec_plain(), has_loop_control(), has_measure(), is_loop_control_gate(), java_double() (+17 more)

### Community 11 - "tools.rs"
Cohesion: 0.10
Nodes (34): bits(), run_json(), bitstring(), Done, drive(), dynamic(), expect_json(), Kind (+26 more)

### Community 12 - "ibm.rs"
Cohesion: 0.26
Nodes (20): API_VERSION, authed(), base(), call(), cancel(), devices(), explain(), form_encode() (+12 more)

### Community 13 - "parse_inner"
Cohesion: 0.13
Nodes (38): angle_close(), block_end(), block_op(), close_kind(), collect_for_body(), cond_or_never(), expand_alias(), expand_body() (+30 more)

### Community 14 - "vscode/package.json"
Cohesion: 0.06
Nodes (36): activationEvents, bugs, url, categories, dependencies, vscode-languageclient@^9.0.1, description, devDependencies (+28 more)

### Community 15 - "Session<'_>"
Cohesion: 0.17
Nodes (17): color(), fail(), flush_output(), highlight(), wanted(), info(), legacy_jline_warning(), paint() (+9 more)

### Community 16 - "with"
Cohesion: 0.05
Nodes (39): defaults, name, runs-on, steps, strategy, run, env, CARGO_TERM_COLOR (+31 more)

### Community 17 - "cmd.rs"
Cohesion: 0.12
Nodes (39): COMMANDS, confirm(), counts_line(), device_detail(), devices(), eprint_line(), error(), fetch() (+31 more)

### Community 18 - "chem.rs"
Cohesion: 0.11
Nodes (33): hamiltonian(), maxcut(), ANSATZ_USAGE, cmul(), Cx, Excitation, excitations(), fail() (+25 more)

### Community 19 - "json"
Cohesion: 0.08
Nodes (26): timed_aer(), main(), series(), timeouts(), compact(), indexed(), main(), random_observable() (+18 more)

### Community 20 - "DESIGN.md"
Cohesion: 0.05
Nodes (38): Border Radius Scale, Brand & Accent, Breakpoints, Buttons, Cards & Containers, Collapsing Strategy, Colors, Components (+30 more)

### Community 21 - "braket.rs"
Cohesion: 0.15
Nodes (31): action(), api(), arn_region(), arns_give_their_region_and_encode_into_paths(), bucket(), cancel(), client_token(), client_tokens_are_32_hex_characters_and_differ() (+23 more)

### Community 22 - "run.py"
Cohesion: 0.09
Nodes (23): check_terms(), compare(), _header(), machine_info(), main(), median(), parse_cliq_expect(), parse_cliq_json() (+15 more)

### Community 23 - "vqe_extras_tests.rs"
Cohesion: 0.12
Nodes (33): uccsd(), uccsd_circuit(), a_gate_may_not_use_two_knobs(), circuit(), every_optimiser_finds_the_ground_state_of_a_small_problem(), fixture_file(), fixtures(), gates_with_the_same_name_share_a_knob() (+25 more)

### Community 24 - "hw/tests.rs"
Cohesion: 0.14
Nodes (31): Measure, lower(), Lowered, merge(), prepare(), a_chain_fits_a_line_with_no_swaps_and_a_triangle_does_not(), a_circuit_without_measure_measures_everything(), a_disconnected_device_cannot_route() (+23 more)

### Community 25 - "config.rs"
Cohesion: 0.12
Nodes (21): ALL, credentials_path(), file_too_open(), file_values(), get(), mask(), masks_show_only_the_end(), now() (+13 more)

### Community 26 - "Provider"
Cohesion: 0.10
Nodes (24): Provider, Braket, Ibm, Ionq, cache_file(), cached_spec(), CATALOG, catalog_spec() (+16 more)

### Community 27 - "release.py"
Cohesion: 0.12
Nodes (50): branch_exists(), bump_lock(), fn(), bump_toml(), case_count(), changelog_section(), cmd_all(), cmd_dispatch() (+42 more)

### Community 28 - ".energy_and_gradient"
Cohesion: 0.19
Nodes (8): angle_and_slope(), Kind, Ph, Rph, Rx, Ry, Rz, Sv

### Community 29 - "inspect.rs"
Cohesion: 0.15
Nodes (21): blurb(), COMMANDS, estimate(), explain(), KEYWORDS, lex(), numbers_keep_their_exponents_and_parameters_are_marked(), qlist() (+13 more)

### Community 30 - "angle_tokens"
Cohesion: 0.60
Nodes (5): angle_tokens(), Tok, Num, Pi, Sym

### Community 31 - "extension.js"
Cohesion: 0.17
Nodes (23): backendArgs(), BACKENDS, commandLine(), DEVICES, quote(), reportArgs(), shellKind(), activate() (+15 more)

### Community 32 - "Mps"
Cohesion: 0.14
Nodes (17): default_limits(), svd_survives_noise_columns(), cadd(), cconj(), cmul(), controlled_matrix(), cscale(), Limits (+9 more)

### Community 33 - "sync.test.js"
Cohesion: 0.06
Nodes (34): assert, fs, test, cliqFiles(), { execFileSync }, fs, grammar(), onigLib (+26 more)

### Community 34 - "numpy"
Cohesion: 0.07
Nodes (37): test_bad_arguments(), test_bell_statevector_and_probabilities(), test_compact_pauli_follows_bit_order(), test_expectation(), test_load_files(), test_matches_command_line(), test_measurement_collapses_and_is_reported(), test_no_shots() (+29 more)

### Community 35 - "README.md"
Cohesion: 0.10
Nodes (17): Changes, Cite, Demo, Development, Editor tools, Features, Install, Learn quantum computing with CLIQ (+9 more)

### Community 36 - "backend_tests.rs"
Cohesion: 0.19
Nodes (29): run_ops(), a_cutoff_alone_bounds_the_loss(), brickwork_source(), clifford_source(), feedback_blocks_run_on_both_backends(), general_source(), ghz_on_many_qubits(), Lcg (+21 more)

### Community 37 - "C"
Cohesion: 0.20
Nodes (17): bit_positions(), dense(), dense_fused(), dense_k(), dense_pair(), dense_run(), dense_run_fma(), for_each_run() (+9 more)

### Community 38 - "ionq.rs"
Cohesion: 0.23
Nodes (21): bad_states_are_errors(), base(), call(), cancel(), counts_add_up_to_the_shots(), devices(), estimate(), key() (+13 more)

### Community 39 - "observe.rs"
Cohesion: 0.20
Nodes (24): bell_state_correlations(), c(), close(), equal_magnitude_state_sums_without_drift(), errors_say_what_is_wrong(), ev(), expand_compact(), Expectation (+16 more)

### Community 40 - "Importer"
Cohesion: 0.36
Nodes (3): Importer, push_block(), R

### Community 41 - "vqe_extras_reference.py"
Cohesion: 0.13
Nodes (7): excitations(), generator(), maxcut_h(), qaoa_state(), sector_ground(), to_sparse_pauli(), uccsd_checks()

### Community 42 - "price.rs"
Cohesion: 0.16
Nodes (21): dry_json(), enrich(), estimate_for(), request_json(), Counts, Prepared, braket_prices_are_a_task_fee_plus_shots(), braket_shot_rate() (+13 more)

### Community 43 - "Tableau"
Cohesion: 0.17
Nodes (5): controlled(), ghz_stabilizers_and_expectations(), measuring_ghz_gives_equal_bits(), Stabilizer, Tableau

### Community 44 - "CLIQ: a small language, statevector simulator and VQE runner for the command line"
Cohesion: 0.09
Nodes (21): 10. Availability, 1. Introduction, 2. The language, 3. Simulator, 4. Interactive prompt, 5. Noise, 6. VQE mode, 7. Validation (+13 more)

### Community 45 - "optim.rs"
Cohesion: 0.16
Nodes (22): cobyla(), cobyla_known_functions(), COBYLA_RHOBEG, COBYLA_RHOEND, dot(), himmel(), himmel_g(), invert() (+14 more)

### Community 46 - "qasm.rs"
Cohesion: 0.10
Nodes (19): CANONICAL, cliq_line(), GateDef, has_cond(), inverse_fixed(), inverse_rot(), Native, native() (+11 more)

### Community 47 - "qasm/tests.rs"
Cohesion: 0.13
Nodes (30): measurement_removes_coherence_and_conditions_are_refused(), for_loops_expand_like_the_original(), for_variable_with_a_count(), macro_arguments_with_arithmetic(), nested_blocks_and_parametric_bodies(), noise_lines_parse(), oracle_forms(), parse_circuit() (+22 more)

### Community 48 - "with"
Cohesion: 0.10
Nodes (20): jobs, paper, name, on, pull_request, push, workflow_dispatch, runs-on (+12 more)

### Community 49 - "Rng"
Cohesion: 0.18
Nodes (3): Backend, MpsBackend, Stabilizer

### Community 50 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+12 more)

### Community 51 - "python/src/lib.rs"
Cohesion: 0.13
Nodes (16): backend_from(), cliq_to_qasm(), err(), Expect, expect_tuple(), expectation(), hamiltonian(), maxcut() (+8 more)

### Community 52 - "Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)"
Cohesion: 0.10
Nodes (20): A1) Connect your Git repository (recommended), A2) Direct upload (no Git), B1) Deploy from source (no Dockerfile needed), B2) Deploy using a Dockerfile (manual container build), Connect website → API, Cost estimate (your usage: ~300 requests/day × 5s), Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API), Domain setup for the API (api.yourdomain.com) (+12 more)

### Community 53 - "web/package.json"
Cohesion: 0.15
Nodes (17): oxlint, @types/node, @types/react, @types/react-dom, typescript, @vitejs/plugin-react, devDependencies, oxlint@^1.97.0 (+9 more)

### Community 54 - "The CLIQ Walkthrough"
Cohesion: 0.13
Nodes (15): 11. Make your own gates: MATRIX, 12. Ask a question: ORACLE, 13. A shaky computer: NOISE, 15. When things go wrong: errors and warnings, 1. What is CLIQ?, 20. Tips, tricks and things to know, 21. Cheat sheet, 2. Quantum ideas in plain words (+7 more)

### Community 55 - "CLIQLang marketing site: plan"
Cohesion: 0.05
Nodes (40): 0. Ground truth: what exists today, 10. Performance budget, 11. Phased build order and estimates, 12. Deployment: GitHub Pages, 13. Risks, open questions and non-goals, 14. Sources, 1. Concept and voice, 2. Site map (+32 more)

### Community 56 - "npm-audit"
Cohesion: 0.06
Nodes (36): name, runs-on, steps, strategy, run, jobs, cargo-audit, npm-audit (+28 more)

### Community 57 - "api.rs"
Cohesion: 0.11
Nodes (23): Backend, Density, Mps, Stabilizer, StateVector, cliq_to_qasm(), convert(), default_seed() (+15 more)

### Community 58 - "Cond"
Cohesion: 0.26
Nodes (10): Cond, And, Never, cond_op(), Or, Term, conditions_parse_and_evaluate(), CondParser (+2 more)

### Community 59 - "Mat2"
Cohesion: 0.26
Nodes (18): arity(), assert_close(), c(), cis(), fixed(), flat(), matrices_match_qiskit(), parametric() (+10 more)

### Community 60 - "Releasing CLIQ"
Cohesion: 0.07
Nodes (23): Code of conduct, Adding a guide-book exercise or example, Build and test, Contributing to CLIQ, Pull requests, Report a bug or ask for a feature, 1. Before you start, 2. `scripts/release.sh prepare X.Y.Z` (+15 more)

### Community 61 - "__init__.py"
Cohesion: 0.23
Nodes (6): _circuit_cls(), from_cirq(), from_qiskit(), to_qiskit(), _circuit(), CliqError

### Community 62 - "contributes"
Cohesion: 0.09
Nodes (22): default, description, type, default, description, type, properties, title (+14 more)

### Community 63 - "repository"
Cohesion: 0.12
Nodes (17): patterns, patterns, patterns, match, name, match, name, patterns (+9 more)

### Community 64 - "density.rs"
Cohesion: 0.24
Nodes (13): c(), expect(), MAX_QUBITS, noise_channels(), noiseless_circuits_stay_pure(), pauli_channel(), probabilities(), purity() (+5 more)

### Community 65 - "Optimizer"
Cohesion: 0.16
Nodes (11): ALL, json_list(), json_num(), json_str(), Optimizer, Bfgs, Cobyla, Lbfgs (+3 more)

### Community 66 - "Circuit"
Cohesion: 0.12
Nodes (4): via_qasm(), Circuit, from_qasm(), load()

### Community 68 - "compilerOptions"
Cohesion: 0.12
Nodes (16): compilerOptions, allowImportingTsExtensions, erasableSyntaxOnly, lib, module, moduleDetection, noEmit, noFallthroughCasesInSwitch (+8 more)

### Community 69 - "CLIQLang Website"
Cohesion: 0.12
Nodes (16): Animations, Browser Support, CLIQLang Website, Colors, Content, Credits, Customization, DEFINE Keyword (+8 more)

### Community 70 - "CLIQ: a quantum circuit language and simulator for the command line"
Cohesion: 0.12
Nodes (12): CLIQ benchmarks, How each tool is run, Reproduce, Workloads, A first circuit, A VQE run, CLIQ: a quantum circuit language and simulator for the command line, How correctness is checked (+4 more)

### Community 72 - "app.js"
Cohesion: 0.13
Nodes (17): here, repo, wasmPath, bars(), esc(), fmt(), GATES, highlightLine() (+9 more)

### Community 73 - "stabilizer.rs"
Cohesion: 0.19
Nodes (18): C, .ONE, .ZERO, clifford_images(), dagger(), decompose(), Img, img_apply() (+10 more)

### Community 74 - "components.json"
Cohesion: 0.12
Nodes (15): aliases, components, hooks, lib, ui, utils, iconLibrary, menuAccent (+7 more)

### Community 75 - "analyze"
Cohesion: 0.08
Nodes (26): name, permissions, runs-on, steps, strategy, jobs, analyze, language (+18 more)

### Community 76 - "fusion.rs"
Cohesion: 0.27
Nodes (12): apply(), apply_sub(), Block, controlled(), embed(), Fuser, Gate, gates() (+4 more)

### Community 77 - "http.rs"
Cohesion: 0.18
Nodes (16): backoff(), config(), config_quotes_everything_a_secret_or_body_can_hold(), curl_program(), curl_version(), curl_versions_are_read(), missing(), once() (+8 more)

### Community 78 - ".resolve"
Cohesion: 0.25
Nodes (11): BitCond, And, Const, Eq, Not, Or, Cnd, And (+3 more)

### Community 79 - "backends.rs"
Cohesion: 0.31
Nodes (14): a_non_clifford_gate_is_an_error_naming_the_line(), bit_order_and_expectations_agree_between_backends(), cliq_file(), count_keys(), field(), ghz(), mps_reports_truncation(), mps_runs_a_ghz_state_of_60_qubits_with_bond_dimension_two() (+6 more)

### Community 80 - "dependencies"
Cohesion: 0.13
Nodes (15): @fontsource-variable/geist, lenis, lucide-react, shadcn, tailwindcss, tw-animate-css, dependencies, @fontsource-variable/geist@^5.3.1 (+7 more)

### Community 81 - "backends.py"
Cohesion: 0.24
Nodes (6): brickwork(), ghz(), qasm_head(), random_clifford(), timed_cliq(), timed_cliq_frun()

### Community 82 - "6. The CLIQ prompt: every command"
Cohesion: 0.14
Nodes (14): 6. The CLIQ prompt: every command, `draw`: a picture of your circuit, `expect <observable>`: the average of a measurement, Feeding commands from a file or a pipe, `forward` (`f`), `backward` (`b`) and `state`, `frun` and then `state`: the quick way, `help`, `recompile`: edit and try again without leaving (+6 more)

### Community 83 - "to_cliq"
Cohesion: 0.17
Nodes (13): qasm_to_cliq(), Phys, lex(), mentions(), T, Id, Num, Phys (+5 more)

### Community 84 - "Call"
Cohesion: 0.23
Nodes (8): Arg, Name, Bit, Fresh, Never, Unknown, Call, Frame

### Community 85 - "SplitText.tsx"
Cohesion: 0.18
Nodes (13): @gsap/react, @gsap/react@^2.1.2, DEFAULT_FROM, DEFAULT_TO, fontsAreLoaded(), getEffect(), Kick, Look (+5 more)

### Community 86 - "Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs"
Cohesion: 0.15
Nodes (13): Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs, Caveats, CLIQ's one-shot modes, Correctness, Findings, Fixed costs (no circuit), Fixed: the `--json` mode, Headline numbers (+5 more)

### Community 87 - "CLIQ → Rust migration plan"
Cohesion: 0.15
Nodes (9): History, CLIQ → Rust migration plan, Dependencies → crates, Effort (rough), Goal, Main risks (from analysis), Open decisions (grilling round 1), Phases (+1 more)

### Community 88 - "Rust migration plan: my-maven-project (Java)"
Cohesion: 0.15
Nodes (12): 1. CLIQ (`.`, portable, 43 test files), Blocked, Maven dependencies, Order by package, Risk guide, Rust migration plan: my-maven-project (Java), `scratch/`, `src/main/java/CLIQ/CLI/` (+4 more)

### Community 89 - ".expr_bp"
Cohesion: 0.27
Nodes (10): E, Bin, Call, Neg, Num, Var, Mod, Ctrl (+2 more)

### Community 90 - "Groups and proposed decision"
Cohesion: 0.15
Nodes (12): A. Scratch programs (not part of the product) (4 export), B. Web server (`CliqWebApplication`) (1 export), C. Benchmarks, demos, optimizer scaffolding (50 export), D. VQE internals replaced by the rebuilt VQE (ADR-016) (36 export), E. Engine library internals (Complex, Vect, Matrix*, Mathlib, QuantumState/Gate/Operations/Measurement/Decoherence, LOG, Oracle*, ComplexArray, ExpressionParser) (84 export), Exact ids, F. Error paths (62), G. ColorUtils, Main.main (17 export) (+4 more)

### Community 91 - "VQE mode audit (Rust build)"
Cohesion: 0.17
Nodes (12): 1. Summary, 2. How it was checked, 3. Correctness results, 4.1 Fixed (with tests, commits `80554f6`, `3e6cc18`), 4.2 Open (not changed; decisions or minor), 4. Issues found, 5.1 Qubits, 5.2 Full runs, before and after (+4 more)

### Community 92 - "index.js"
Cohesion: 0.18
Nodes (6): assert, path, sleep(), tests, until(), vscode

### Community 93 - "server.test.js"
Cohesion: 0.17
Nodes (11): default, description, items, type, type, cliq.run.extraArgs, restartServer(), start() (+3 more)

### Community 94 - "groups"
Cohesion: 0.10
Nodes (19): patterns, actions, python-crate-minor-and-patch, rust-minor-and-patch, vscode-minor-and-patch, wasm-minor-and-patch, web-minor-and-patch, update-types (+11 more)

### Community 95 - "1"
Cohesion: 0.18
Nodes (11): name, captures, match, captures, match, 1, captures, match (+3 more)

### Community 96 - "steps"
Cohesion: 0.18
Nodes (11): run, test, shell, if, name, run, working-directory, defaults (+3 more)

### Community 97 - "deploy"
Cohesion: 0.05
Nodes (40): runs-on, steps, concurrency, cancel-in-progress, group, environment, if, needs (+32 more)

### Community 98 - "M"
Cohesion: 0.22
Nodes (25): clifford_gates_are_told_from_the_rest(), is_clifford_1q(), pauli_y(), dagger(), eye(), from_c(), hadamard(), is_exact_x() (+17 more)

### Community 99 - "make_logo.py"
Cohesion: 0.33
Nodes (5): iconA(), lockup(), png(), px(), svg()

### Community 100 - "__init__.py"
Cohesion: 0.23
Nodes (5): expectation(), probabilities(), run(), statevector(), to_qasm()

### Community 101 - "14. Finding the lowest energy: VQE mode"
Cohesion: 0.20
Nodes (10): 14.1 The idea, 14.2 A first VQE, 14.3 Writing a Hamiltonian, 14.4 The results file, 14.5 Rules for VQE circuits, 14.6 Other optimisers and starting points, 14.7 Sharing a knob between gates, 14.8 Ready-made circuits: UCCSD and QAOA (+2 more)

### Community 102 - "publish"
Cohesion: 0.20
Nodes (10): name, url, publish, id-token, environment, if, name, needs (+2 more)

### Community 103 - "with"
Cohesion: 0.20
Nodes (10): with, args, command, manylinux, merge-multiple, name, path, python-version (+2 more)

### Community 104 - "python.yml"
Cohesion: 0.20
Nodes (9): env, CARGO_TERM_COLOR, name, on, pull_request, push, workflow_dispatch, permissions (+1 more)

### Community 105 - "wheels"
Cohesion: 0.22
Nodes (10): jobs, sdist, wheels, runs-on, steps, uses, name, needs (+2 more)

### Community 106 - "with"
Cohesion: 0.20
Nodes (10): with, args, command, manylinux, name, path, python-version, target (+2 more)

### Community 107 - "_call"
Cohesion: 0.17
Nodes (8): Unreleased, _call(), hamiltonian(), maxcut(), uccsd(), vqe(), VqeResult, From Python and Jupyter

### Community 108 - "combos.rs"
Cohesion: 0.22
Nodes (24): a_matrix_named_like_an_alias_wins(), bit_order_flips_compact_pauli_strings_in_every_mode(), busy_circuit(), close(), controlled_gate_alias_mistakes_are_explained(), controlled_gate_aliases_match_the_two_list_form(), controlled_gate_aliases_work_in_blocks_and_export(), counts_of() (+16 more)

### Community 109 - "button.tsx"
Cohesion: 0.22
Nodes (8): @base-ui/react, class-variance-authority, cn, @base-ui/react@^1.9.0, class-variance-authority@^0.7.1, cn@^0.5.2, Button(), buttonVariants

### Community 110 - "App.tsx"
Cohesion: 0.31
Nodes (6): gsap, react, react-dom, react-dom@^19.3.1, App(), initSmoothScroll()

### Community 111 - "5. Entanglement"
Cohesion: 0.22
Nodes (9): 5.1 Controlled gates, 5.2 A Bell pair, 5.3 What makes a state entangled, 5.4 More entanglement, 5.5 SWAP, 5. Entanglement, Exercises, Going further: a thousand qubits (+1 more)

### Community 112 - "10. Noise and error correction"
Cohesion: 0.22
Nodes (9): 10.1 Kinds of noise, 10.2 The idea of a code: repetition, 10.3 Finding the error without looking at the data, 10.4 Phase flips, 10.5 The real thing, 10. Noise and error correction, Exercises, Going further: exact noise (+1 more)

### Community 113 - "Medium Priority Issues (Should Address)"
Cohesion: 0.22
Nodes (9): 11. Exception Handling via String Matching, 12. Large File Size for CliqExecutor, 13. Inconsistent Error Messages, 14. Test Files Not Using JUnit Annotations, 15. COBYLA Optimizer Simplified Implementation, 16. Missing Null Checks in Quantum Operations, 17. Magic Numbers in Configuration, 18. Bug in subtractArray Method (+1 more)

### Community 114 - "Code Review Report"
Cohesion: 0.11
Nodes (19): Code Review Report, Conclusion, Current State, Directory Structure, Documentation Assessment, Documentation Needs, Executive Summary, Final Thoughts (+11 more)

### Community 115 - "19. Real quantum hardware"
Cohesion: 0.20
Nodes (10): 19.1 Look at the circuit first, 19.2 Check it for a device: `--dry-run`, 19.3 Sign in, 19.4 See the devices, 19.5 Run it, 19.6 Jobs, 19.6b The same commands at the `cliq>` prompt, 19.7 What CLIQ changes in your circuit (+2 more)

### Community 116 - "backend_qiskit_check.py"
Cohesion: 0.13
Nodes (10): check_mps(), check_stabilizer(), check_truncation(), clifford_circuit(), cliq(), general_circuit(), random_label(), cliq_order() (+2 more)

### Community 117 - "jobs"
Cohesion: 0.22
Nodes (8): if, name, runs-on, jobs, check-version, name, permissions, contents

### Community 118 - "par.rs"
Cohesion: 0.33
Nodes (6): max_qubits(), configured(), map(), pool(), split(), threads()

### Community 119 - "1. Qubits and the X gate"
Cohesion: 0.25
Nodes (8): 1.1 Bits and qubits, 1.2 Your first circuit, 1.3 Several qubits, 1.4 Gates are reversible, 1.5 How the exercises work, 1. Qubits and the X gate, Exercises, Summary

### Community 120 - "3. Phase and rotations"
Cohesion: 0.25
Nodes (8): 3.1 Phase gates, 3.2 Global and relative phase, 3.3 The Bloch sphere picture, 3.4 Rotation gates, 3.5 Changing basis, 3. Phase and rotations, Exercises, Summary

### Community 121 - "11. VQE: finding the lowest energy"
Cohesion: 0.25
Nodes (8): 11.1 Energy as a measurement, 11.2 The variational idea, 11.3 VQE in CLIQ, 11.4 The hydrogen molecule, 11. VQE: finding the lowest energy, Exercises, Summary, Where next

### Community 122 - "2"
Cohesion: 0.25
Nodes (8): name, 2, captures, match, captures, match, macro, named-argument

### Community 123 - "3"
Cohesion: 0.25
Nodes (8): name, 3, captures, match, captures, match, define, noise

### Community 124 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, render, value, body, attributes (+7 more)

### Community 125 - "2. Superposition"
Cohesion: 0.29
Nodes (7): 2.1 Amplitudes, 2.2 The Hadamard gate, 2.3 Interference: H twice, 2.4 Many qubits in superposition, 2. Superposition, Exercises, Summary

### Community 126 - "4. Measurement"
Cohesion: 0.29
Nodes (7): 4.1 The rules of measurement, 4.2 Measuring one qubit of several, 4.3 Doing something with the result, 4.4 Measuring in another basis, 4. Measurement, Exercises, Summary

### Community 127 - "7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani"
Cohesion: 0.29
Nodes (7): 7.1 Functions as circuits, 7.2 Phase kickback, 7.3 Deutsch-Jozsa, 7.4 Bernstein-Vazirani, 7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani, Exercises, Summary

### Community 128 - "High Priority Issues (Should Fix Soon)"
Cohesion: 0.29
Nodes (7): 10. Duplicate Import Statement, 5. Float Precision for Quantum Computations, 6. Fixed Random Seed Reducing Reproducibility Control, 7. Potential Integer Overflow in Quantum State Dimension, 8. BLAS Optimization Not Actually Implemented, 9. Unused Database Configuration, High Priority Issues (Should Fix Soon)

### Community 129 - "17. Working with other tools: OpenQASM and JSON"
Cohesion: 0.29
Nodes (7): 17.1 Open an OpenQASM file, 17.2 Turn a CLIQ circuit into OpenQASM, 17.3 Results for other programs: `--json`, 17.4 Measurement tools: `--expect`, `--qubits`, `--memory`, 17.5 Big circuits: `--backend stabilizer` and `--backend mps`, 17.6 Speed: threads, SIMD and gate fusion, 17. Working with other tools: OpenQASM and JSON

### Community 130 - "3. Getting CLIQ onto your computer"
Cohesion: 0.29
Nodes (7): 3.1 What you need, 3.2 Build CLIQ, 3.3 Run CLIQ without installing it, 3.4 Install a `cliq` command you can use anywhere, 3.5 The command line, 3.6 For developers: run the tests, 3. Getting CLIQ onto your computer

### Community 131 - "7. The CLIQ language: gates"
Cohesion: 0.29
Nodes (7): 7.1 The two ways to write a gate, 7.2 Simple gates, 7.3 Controls, Toffoli and SWAP, 7.4 Ranges, 7.5 Rotation gates (gates with an angle), 7.6 More standard gates, 7. The CLIQ language: gates

### Community 132 - "CLIQ for VS Code"
Cohesion: 0.29
Nodes (7): CLIQ for VS Code, Develop, Features, Install, Links, Requirements, Settings

### Community 133 - "ci.yml"
Cohesion: 0.13
Nodes (14): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, RUST_ANYTHING_VERSION, name, on (+6 more)

### Community 134 - "steps"
Cohesion: 0.38
Nodes (7): steps, TAG, steps, env, name, run, uses

### Community 135 - "include"
Cohesion: 0.29
Nodes (7): manylinux, os, target, include, fail-fast, matrix, strategy

### Community 136 - "classify"
Cohesion: 0.43
Nodes (7): classify(), Kind, Generic, One, Phase, Swap, Two

### Community 137 - "Submitting CLIQ to JOSS, with a Zenodo DOI"
Cohesion: 0.29
Nodes (6): 0. Check eligibility first, 1. Finish the draft, 2. Turn on Zenodo archiving (once), 3. Make a release, 4. Submit (once eligible), Submitting CLIQ to JOSS, with a Zenodo DOI

### Community 138 - "re"
Cohesion: 0.21
Nodes (8): python_blocks(), test_main_readme_example_runs(), test_quick_start_block_runs(), lock_version(), main(), read(), toml_key(), toml_version()

### Community 139 - "Benchmarks: stabilizer and MPS backends"
Cohesion: 0.33
Nodes (5): Benchmarks: stabilizer and MPS backends, For scale: the state vector at its 24-qubit limit, GHZ states, Low-entanglement circuits (12 brickwork layers of Ry, Rz, CX, bond limit 16: the exact state needs bond 64), Random Clifford circuits (H S Sdg X Y Z layers, then CX/CZ on random pairs)

### Community 140 - "6. Teleportation and superdense coding"
Cohesion: 0.33
Nodes (6): 6.1 Why not just copy the qubit?, 6.2 The teleportation protocol, 6.3 Superdense coding, 6. Teleportation and superdense coding, Exercises, Summary

### Community 141 - "8. Grover's search"
Cohesion: 0.33
Nodes (6): 8.1 The idea: amplify the marked answer, 8.2 Building the diffuser, 8.3 More rounds, 8. Grover's search, Exercises, Summary

### Community 142 - "9. The quantum Fourier transform"
Cohesion: 0.33
Nodes (6): 9.1 What the QFT does, 9.2 The circuit, 9.3 Phase estimation, 9. The quantum Fourier transform, Exercises, Summary

### Community 143 - "Appendix"
Cohesion: 0.33
Nodes (6): Appendix, Detailed Code Snippets, Fix for CORS Configuration (CliqWebApplication.java), Fix for Thread-Safe Output Capture (CliqController.java), Glossary, References & Resources

### Community 144 - "Future Enhancement Recommendations"
Cohesion: 0.33
Nodes (6): Future Enhancement Recommendations, HPC Optimization Opportunities, Long-term (6+ months), Medium-term (3-6 months), Quantum Computing Opportunities, Short-term (1-3 months)

### Community 145 - "16. Big projects: complete examples"
Cohesion: 0.33
Nodes (6): 16.1 Project: quantum teleportation, 16.2 Project: Grover's search, find the secret in one try, 16.3 Project: a GHZ state, then make it noisy, 16.4 Project: VQE for two magnets, 16.5 Project: the full tour on one circuit, 16. Big projects: complete examples

### Community 146 - "18. Editors, Python, and the guide book"
Cohesion: 0.33
Nodes (6): 18.1 VS Code, 18.2 Any editor: `cliq lsp`, 18.3 The browser playground, 18.4 The guide book and `cliq check`, 18.5 Python and Jupyter, 18. Editors, Python, and the guide book

### Community 147 - "cliq.tmLanguage.json"
Cohesion: 0.33
Nodes (5): fileTypes, name, patterns, $schema, scopeName

### Community 148 - "matrix"
Cohesion: 0.40
Nodes (6): os, python, fail-fast, matrix, strategy, strategy

### Community 149 - "Scope"
Cohesion: 0.22
Nodes (12): defines_and_macros(), expand_macro(), is_ident(), is_word(), Macro, macro_bindings(), macro_value(), macro_value_ok() (+4 more)

### Community 150 - ".oxlintrc.json"
Cohesion: 0.33
Nodes (5): plugins, rules, react/only-export-components, react/rules-of-hooks, $schema

### Community 151 - "Learn quantum circuits with CLIQ"
Cohesion: 0.40
Nodes (5): Contents, Conventions, Getting started, How to do an exercise, Learn quantum circuits with CLIQ

### Community 152 - "Low Priority Issues (Nice to Have)"
Cohesion: 0.40
Nodes (5): 19. Inconsistent Code Style, 20. Missing Package-Level Documentation, 21. Deprecated Method Usage Pattern, 22. Verbose State Printing, Low Priority Issues (Nice to Have)

### Community 153 - "Critical Issues (Must Fix Immediately)"
Cohesion: 0.40
Nodes (5): 1. Hardcoded Database Credentials in Configuration, 2. Overly Permissive CORS Configuration, 3. System.out/System.err Redirection Without Thread Safety, 4. Arbitrary Code Execution via Web API, Critical Issues (Must Fix Immediately)

### Community 154 - "8. Measuring, and making decisions"
Cohesion: 0.40
Nodes (5): 8.1 `MEASURE`, 8.2 `if`: do something only when a measurement says so, 8.3 Bigger conditions, 8.4 `while`: repeat as long as something is true, 8. Measuring, and making decisions

### Community 155 - "captures"
Cohesion: 0.40
Nodes (5): name, 4, captures, match, matrix

### Community 156 - "include"
Cohesion: 0.40
Nodes (5): manylinux, os, python, target, include

### Community 157 - "Blk"
Cohesion: 0.40
Nodes (5): Blk, For, If, While, With

### Community 158 - "Faster simulation: plan"
Cohesion: 0.40
Nodes (4): Faster simulation: plan, Status, Steps, in order, What the fast simulators do

### Community 159 - "CLIQ for Python"
Cohesion: 0.33
Nodes (5): CLIQ for Python, Example notebook, Still in the `cliq` command, Tests, VQE

### Community 160 - "scripts"
Cohesion: 0.40
Nodes (5): scripts, build, dev, lint, preview

### Community 161 - "tsconfig.json"
Cohesion: 0.40
Nodes (4): compilerOptions, paths, files, references

### Community 163 - "attach"
Cohesion: 0.15
Nodes (13): if, name, needs, permissions, runs-on, defaults, run, jobs (+5 more)

### Community 164 - "Testing & Quality Assurance"
Cohesion: 0.50
Nodes (4): Current Test Coverage, Suggested Test Cases, Testing & Quality Assurance, Testing Recommendations

### Community 165 - "body"
Cohesion: 0.15
Nodes (12): description, label, render, body, attributes, id, type, validations (+4 more)

### Community 166 - "10. Names and recipes: DEFINE, MACRO, WITH"
Cohesion: 0.50
Nodes (4): 10.1 `DEFINE`: give a value a name, 10.2 `MACRO`: a reusable recipe, 10.3 `WITH`: names for just one block, 10. Names and recipes: DEFINE, MACRO, WITH

### Community 167 - "9. Loops"
Cohesion: 0.50
Nodes (4): 9.1 Repeat a number of times, 9.2 A loop variable, 9.3 `break` and `continue`, 9. Loops

### Community 168 - "wheels"
Cohesion: 0.50
Nodes (4): wheels, name, runs-on, steps

### Community 169 - "on"
Cohesion: 0.50
Nodes (4): on, release, workflow_dispatch, types

### Community 170 - "Fallback breakdown (265 of 1531 recorded cases still go to the jar)"
Cohesion: 0.50
Nodes (3): Fallback breakdown (265 of 1531 recorded cases still go to the jar), Status after ADR-039 and ADR-040, Status after ADR-041

### Community 171 - "Port map: my-maven-project"
Cohesion: 0.50
Nodes (3): Not ported yet, Port map: my-maven-project, Ports

### Community 172 - "React + TypeScript + Vite"
Cohesion: 0.50
Nodes (3): Expanding the Oxlint configuration, React Compiler, React + TypeScript + Vite

### Community 173 - "run"
Cohesion: 0.22
Nodes (9): defaults, run, defaults, lint, defaults, name, runs-on, steps (+1 more)

### Community 174 - "jobs"
Cohesion: 0.19
Nodes (14): jobs, playground, versions, vscode-extension, runs-on, steps, run, uses (+6 more)

### Community 175 - "bitstring"
Cohesion: 0.67
Nodes (3): match, name, bitstring

### Community 176 - "constant"
Cohesion: 0.67
Nodes (3): match, name, constant

### Community 177 - "function"
Cohesion: 0.67
Nodes (3): match, name, function

### Community 178 - "logic-word"
Cohesion: 0.67
Nodes (3): match, name, logic-word

### Community 179 - "number"
Cohesion: 0.67
Nodes (3): match, name, number

### Community 180 - "statement-keyword"
Cohesion: 0.67
Nodes (3): statement-keyword, captures, match

### Community 181 - "sdist"
Cohesion: 0.67
Nodes (3): sdist, runs-on, steps

### Community 182 - "steps"
Cohesion: 0.29
Nodes (7): defaults, runs-on, steps, build-test-replay, id, if, name

### Community 184 - "cliq"
Cohesion: 0.67
Nodes (3): cliq, cliq-python, cliq-wasm

### Community 199 - "steps"
Cohesion: 0.36
Nodes (10): steps, steps, steps, steps, id, if, name, run (+2 more)

### Community 200 - "tests/lsp.rs"
Cohesion: 0.21
Nodes (7): Client, cliq_files(), diagnostics_agree_with_the_cli_on_every_example(), handles_unicode_and_odd_text(), repo(), session_over_stdio(), survives_garbage_and_exits_nonzero_without_shutdown()

### Community 201 - "publish"
Cohesion: 0.22
Nodes (9): publish, on, release, workflow_dispatch, default, description, type, types (+1 more)

### Community 202 - "Changelog"
Cohesion: 0.40
Nodes (5): 0.1.0, 0.2.0, 0.3.0, 0.4.0, Changelog

### Community 203 - "Z"
Cohesion: 0.30
Nodes (14): apply_h(), braket_single(), dot(), energy(), i_pow(), jacobi_eigenvalues(), lanczos_lowest(), lowest_eigenvalues_dense() (+6 more)

### Community 204 - "open-vsx"
Cohesion: 0.29
Nodes (7): OVSX_PAT, open-vsx, env, if, name, needs, runs-on

### Community 205 - "marketplace"
Cohesion: 0.22
Nodes (9): VSCE_PAT, marketplace, env, if, name, needs, permissions, runs-on (+1 more)

### Community 206 - "with"
Cohesion: 0.29
Nodes (7): with, cache, cache-dependency-path, if-no-files-found, name, node-version, path

### Community 207 - "__init__.py"
Cohesion: 0.15
Nodes (6): _qiskit_order(), _reverse_bits(), SimResult, simulate(), _source(), Other simulators

### Community 208 - "Changelog"
Cohesion: 0.33
Nodes (6): 1.0.0 and 0.1.0-preview, 2.0.0 (2026-12-10), 2.1.0 (2026-12-11), 2.2.0 (2026-12-12), 2.3.0 (2026-12-12), Changelog

### Community 209 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, package, test, test:integration, vscode:prepublish

### Community 210 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 211 - "build-test-other-os"
Cohesion: 0.33
Nodes (6): runs-on, steps, strategy, build-test-other-os, os, matrix

### Community 212 - "ref_node_path"
Cohesion: 0.33
Nodes (4): @tailwindcss/vite, vite, @tailwindcss/vite@^4.3.5, vite@^8.4.3

### Community 213 - "prompt.rs"
Cohesion: 0.12
Nodes (24): main(), BOLD, CYAN, GREEN, paint(), choose_device(), command(), FILE_COMMANDS (+16 more)

### Community 214 - "package"
Cohesion: 0.40
Nodes (5): package, file, name, outputs, runs-on

### Community 215 - "Quick start"
Cohesion: 0.40
Nodes (5): Bit order, OpenQASM, Qiskit and Cirq, Quick start, Results

### Community 216 - "Performance Analysis"
Cohesion: 0.50
Nodes (4): Computational Complexity, Performance Analysis, Resource Utilization, Scalability Assessment

### Community 217 - "format"
Cohesion: 0.40
Nodes (5): continue-on-error, name, runs-on, steps, format

### Community 218 - "lower.rs"
Cohesion: 0.24
Nodes (17): angle(), as_isa(), as_named(), count(), Dialect, Braket, Std, MAX_CONTROLS (+9 more)

### Community 220 - "env"
Cohesion: 0.67
Nodes (3): GH_TOKEN, TAG, env

### Community 221 - "Flow"
Cohesion: 0.67
Nodes (3): Flow, Break, Continue

### Community 224 - "State"
Cohesion: 0.24
Nodes (5): break_and_continue_run(), final_probs(), fusion_matches_gate_by_gate(), measure_collapses(), State

### Community 225 - "HOp"
Cohesion: 0.23
Nodes (12): all_to_all(), cx_to_cz(), embed(), Graph, greedy(), HOp, Cx, Cz (+4 more)

### Community 226 - "parametric"
Cohesion: 0.30
Nodes (14): angle_with(), Cx, cx_div(), cx_exp(), cx_ln(), cx_mul(), ex_atom(), ex_power() (+6 more)

### Community 227 - "measurement.rs"
Cohesion: 0.27
Nodes (12): bad_observables_fail_with_a_reason(), BELL, cliq(), compact_strings_follow_the_bit_order(), expect_in_json_has_every_digit(), expect_prints_exact_values(), field(), json_reports_the_seed_it_used() (+4 more)

### Community 228 - "vqe_extras.rs"
Cohesion: 0.26
Nodes (12): bad_options_are_errors_not_file_names(), cliq(), default_runs_write_the_json_they_always_wrote(), field(), H2, H2_FCI, h2_from_openfermion_reaches_fci_with_every_optimiser(), h2_run() (+4 more)

### Community 229 - "minimise_with"
Cohesion: 0.33
Nodes (8): Ansatz, bfgs(), Compiled, minimise(), minimise_on(), minimise_with(), Rng64, ValueAndGradient

### Community 230 - "z"
Cohesion: 0.44
Nodes (6): cis(), csqrt(), same_up_to_phase(), sqrt_unitary(), Z, z()

### Community 231 - ".op"
Cohesion: 0.36
Nodes (4): angle(), args(), Exporter, qubits()

### Community 232 - "steps"
Cohesion: 0.33
Nodes (6): CLIQ_BIN, vscode-integration, env, working-directory, runs-on, steps

### Community 233 - "msrv"
Cohesion: 0.40
Nodes (5): msrv, defaults, name, runs-on, steps

### Community 234 - "playwright-firefox"
Cohesion: 0.50
Nodes (3): npx, playwright-firefox, @playwright/mcp

### Community 235 - "4. Your first program"
Cohesion: 0.67
Nodes (3): 4.1 A quantum coin, 4.2 Two coins that always agree, 4. Your first program

## Knowledge Gaps
- **92 isolated node(s):** `npx`, `@playwright/mcp`, `cliq-wasm`, `Never`, `Pi` (+87 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1400 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `The CLIQ Walkthrough` connect `The CLIQ Walkthrough` to `17. Working with other tools: OpenQASM and JSON`, `3. Getting CLIQ onto your computer`, `7. The CLIQ language: gates`, `14. Finding the lowest energy: VQE mode`, `10. Names and recipes: DEFINE, MACRO, WITH`, `WALKTHROUGH.md`, `9. Loops`, `4. Your first program`, `16. Big projects: complete examples`, `18. Editors, Python, and the guide book`, `19. Real quantum hardware`, `6. The CLIQ prompt: every command`, `8. Measuring, and making decisions`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Are the 32 inferred relationships involving `parse_circuit()` (e.g. with `diagnose()` and `parse()`) actually correct?**
  _`parse_circuit()` has 32 INFERRED edges - model-reasoned connections that need verification._
- **What connects `npx`, `@playwright/mcp`, `cliq-wasm` to the rest of the system?**
  _92 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hardware.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1076555023923445 - nodes in this community are weakly interconnected._
- **Why does `Result` connect `Result` to `__init__.py`, `__init__.py`, `CLIQ → Rust migration plan`, `Quick start`, `Rust migration plan: my-maven-project (Java)`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `Rng` (e.g. with `feedback_blocks_run_on_both_backends()` and `ghz_on_many_qubits()`) actually correct?**
  _`Rng` has 14 INFERRED edges - model-reasoned connections that need verification._
- **Should `native.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.044427989633469084 - nodes in this community are weakly interconnected._