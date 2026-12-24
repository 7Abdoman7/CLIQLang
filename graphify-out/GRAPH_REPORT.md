# Graph Report - CLIQLang  (2026-12-24)

## Corpus Check
- 261 files · ~352,891 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 184 file(s) not represented in the graph (top: .cliq 125, .qasm 30, (none) 13)
- WARNING: 184 of 468 files seen (39%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 4410 nodes · 9880 edges · 257 communities (225 shown, 32 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 534 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `67f1460d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- hardware.rs
- docs.rs
- native.rs
- banner.rs
- check.rs
- Decisions (ADRs)
- native/lsp.rs
- draw.rs
- .energy_and_gradient
- Circuit.tsx
- .exec_with
- backend.rs
- App.tsx
- Op
- vscode/package.json
- session
- release.yml
- cmd.rs
- chem.rs
- json
- DESIGN.md
- braket.rs
- run.py
- vqe_extras_tests.rs
- vqe.rs
- config.rs
- Provider
- release.py
- Nav.tsx
- inspect.rs
- combos.rs
- extension.js
- C
- sync.test.js
- numpy
- README.md
- Rng
- kernels.rs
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
- Json
- compilerOptions
- python/src/lib.rs
- Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)
- web/package.json
- The CLIQ Walkthrough
- CLIQLang marketing site: plan
- npm-audit
- api.rs
- Cond
- tests/lsp.rs
- Releasing CLIQ
- prompt.rs
- cliq.run.extraArgs
- repository
- density.rs
- tools.rs
- react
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
- ibm.rs
- .resolve
- backends.rs
- motion.ts
- shapes.ts
- 6. The CLIQ prompt: every command
- to_cliq
- is_ident
- helper.js
- Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs
- CLIQ → Rust migration plan
- Rust migration plan: my-maven-project (Java)
- .expr_bp
- Groups and proposed decision
- VQE mode audit (Rust build)
- index.js
- steps
- groups
- 1
- test
- pages.yml
- lower.rs
- make_logo.py
- __init__.py
- 14. Finding the lowest energy: VQE mode
- publish
- with
- python.yml
- wheels
- with
- wasm/src/lib.rs
- test_hardware.py
- classify
- parametric
- 5. Entanglement
- 10. Noise and error correction
- Medium Priority Issues (Should Address)
- Code Review Report
- 19. Real quantum hardware
- check_release.py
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
- vercel.json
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
- About.tsx
- .oxlintrc.json
- Learn quantum circuits with CLIQ
- Low Priority Issues (Nice to Have)
- Backend
- 8. Measuring, and making decisions
- captures
- include
- Blk
- Faster simulation: plan
- Optimizer
- web/vercel.json
- tsconfig.json
- scripts.js
- attach
- Testing & Quality Assurance
- body
- 10. Names and recipes: DEFINE, MACRO, WITH
- 9. Loops
- wheels
- deploy
- Fallback breakdown (265 of 1531 recorded cases still go to the jar)
- Port map: my-maven-project
- CLIQ website
- backend_qiskit_check.py
- with
- bitstring
- constant
- function
- logic-word
- number
- statement-keyword
- gen-book.mjs
- with
- VQE audit (Java original, before the Rust port)
- cliq
- Features.tsx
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
- dependencies
- publish
- Changelog
- Z
- open-vsx
- marketplace
- with
- Feature parity
- Changelog
- vqe_extras.rs
- contact_links
- measurement.rs
- .op
- hardware.py
- package
- CLIQ for Python
- steps
- steps
- gen-facts.mjs
- pull_request_template.md
- env
- Performance Analysis
- CLAUDE.md
- release.sh script
- on
- After a release: is it really out?
- Conclusion
- SplitText.tsx
- .__init__
- .add
- steps
- with
- Cliq
- on
- build
- include
- publish
- pytest
- minimise_with
- Backend
- on
- contributes
- VqeResult
- button.tsx
- plot.py
- scripts
- shadcn
- FUNDING.yml

## God Nodes (most connected - your core abstractions)
1. `C` - 77 edges
2. `Op` - 60 edges
3. `parse_circuit()` - 60 edges
4. `Rng` - 47 edges
5. `parse_inner()` - 44 edges
6. `Provider` - 43 edges
7. `Importer` - 39 edges
8. `session()` - 38 edges
9. `Session<'_>` - 36 edges
10. `react` - 34 edges

## Surprising Connections (you probably didn't know these)
- `2.4.0 (2026-12-22)` --references--> `hamiltonian()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `2.4.0 (2026-12-22)` --references--> `maxcut()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `2.4.0 (2026-12-22)` --references--> `SimResult`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `2.4.0 (2026-12-22)` --references--> `simulate()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `2.4.0 (2026-12-22)` --references--> `uccsd()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py

## Import Cycles
- 1-file cycle: `my-maven-project/rust/app/src/native/hw/io.rs -> my-maven-project/rust/app/src/native/hw/io.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/backend.rs -> my-maven-project/rust/app/src/native/tools.rs -> my-maven-project/rust/app/src/native/backend.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/optim.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native/optim.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/hw/config.rs -> my-maven-project/rust/app/src/native/hw/mod.rs -> my-maven-project/rust/app/src/native/hw/config.rs`
- 2-file cycle: `python/cliq/__init__.py -> python/cliq/hardware.py -> python/cliq/__init__.py`
- 3-file cycle: `web/src/book/Book.tsx -> web/src/book/Prose.tsx -> web/src/book/data.ts -> web/src/book/Book.tsx`
- 3-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/observe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/backend.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/qasm.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/density.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 4-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/tools.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/backend.rs -> my-maven-project/rust/app/src/native/observe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/density.rs -> my-maven-project/rust/app/src/native/observe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/tools.rs -> my-maven-project/rust/app/src/native/observe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/observe.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native/optim.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/backend.rs -> my-maven-project/rust/app/src/native/tools.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`
- 5-file cycle: `my-maven-project/rust/app/src/lib.rs -> my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/backend.rs -> my-maven-project/rust/app/src/native/mps.rs -> my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/lib.rs`

## Communities (257 total, 32 thin omitted)

### Community 0 - "hardware.rs"
Cohesion: 0.11
Nodes (62): a_failed_job_reports_its_reason_and_exits_nonzero(), a_paid_device_is_refused_at_the_prompt_without_yes_and_sent_with_it(), a_real_run_without_confirmation_is_refused_and_sends_nothing(), a_rejected_key_is_explained_without_echoing_it(), a_submit_is_never_retried(), an_unreachable_server_is_a_clear_error(), answering_no_at_the_prompt_sends_nothing(), bad_arguments_are_explained() (+54 more)

### Community 1 - "docs.rs"
Cohesion: 0.17
Nodes (23): anchors(), Block, cliq(), cliq_code_blocks_in_the_docs_run(), cliq_src(), every_example_file_runs_and_every_error_example_complains(), files_in(), fill_knobs() (+15 more)

### Community 2 - "native.rs"
Cohesion: 0.04
Nodes (74): arith_atom(), arith_product(), arith_sum(), ascii_outside_comments(), assert_amps(), BRIGHT_BLUE, conditions_parse_and_evaluate(), Custom (+66 more)

### Community 3 - "banner.rs"
Cohesion: 0.16
Nodes (21): banner(), colour_depths(), Depth, Ansi16, Ansi256, depth_follows_environment(), depth_from(), Mono (+13 more)

### Community 4 - "check.rs"
Cohesion: 0.08
Nodes (62): align(), basis(), bits_of(), book(), c(), Case, check_rules(), Cmp (+54 more)

### Community 5 - "Decisions (ADRs)"
Cohesion: 0.03
Nodes (63): ADR-001: Scope, ADR-002: Web API, ADR-003: Equivalence bar, ADR-004: Precision, ADR-005: Randomness, ADR-006: REPL, ADR-007: Numerics, ADR-008: Checkpoints and cutover (+55 more)

### Community 6 - "native/lsp.rs"
Cohesion: 0.09
Nodes (51): at(), byte_of(), clean_file_has_no_diagnostics(), code_of(), completion(), completion_at_line_start_offers_gates_and_user_names(), completion_in_brackets_and_after_noise(), CONSTANTS (+43 more)

### Community 7 - "draw.rs"
Cohesion: 0.06
Nodes (49): a_matrix_named_swap_is_still_one_box(), a_matrix_on_several_qubits_is_one_box(), a_wide_gate_gets_a_segment_of_its_own(), block_and_loop_labels_are_written_out(), Builder, Cell, Col, color_from() (+41 more)

### Community 8 - ".energy_and_gradient"
Cohesion: 0.14
Nodes (14): angle_and_slope(), dagger(), fixed_matrix(), Kind, Ph, Rph, Rx, Ry (+6 more)

### Community 9 - "Circuit.tsx"
Cohesion: 0.09
Nodes (36): lucide-react, Book(), markRead(), pass(), Contents(), exerciseCount, Bars(), Circuit() (+28 more)

### Community 10 - ".exec_with"
Cohesion: 0.08
Nodes (25): exec(), MpsBackend, break_and_continue_run(), CondOp, exec_plain(), final_probs(), Flow, Break (+17 more)

### Community 11 - "backend.rs"
Cohesion: 0.24
Nodes (15): bitstring(), Done, drive(), dynamic(), expect_json(), Kind, Mps, Stabilizer (+7 more)

### Community 12 - "App.tsx"
Cohesion: 0.10
Nodes (37): App(), notes, Probabilities(), Tally(), QuantumField(), Chip(), Section(), Stage() (+29 more)

### Community 13 - "Op"
Cohesion: 0.11
Nodes (46): angle_close(), block_end(), block_op(), Circuit, close_kind(), collect_for_body(), cond_op(), cond_or_never() (+38 more)

### Community 14 - "vscode/package.json"
Cohesion: 0.05
Nodes (42): activationEvents, bugs, url, categories, dependencies, vscode-languageclient@^9.0.1, description, devDependencies (+34 more)

### Community 15 - "session"
Cohesion: 0.15
Nodes (18): absolute_path(), color(), fail(), fmt_f(), highlight(), wanted(), info(), paint() (+10 more)

### Community 16 - "release.yml"
Cohesion: 0.25
Nodes (7): name, runs-on, env, CARGO_TERM_COLOR, jobs, check-tag, name

### Community 17 - "cmd.rs"
Cohesion: 0.10
Nodes (43): COMMANDS, confirm(), device_detail(), devices(), eprint_line(), error(), fetch(), fetch_and_print() (+35 more)

### Community 18 - "chem.rs"
Cohesion: 0.12
Nodes (31): maxcut(), ANSATZ_USAGE, cmul(), Cx, Excitation, excitations(), fail(), generator() (+23 more)

### Community 19 - "json"
Cohesion: 0.08
Nodes (26): brickwork(), ghz(), qasm_head(), random_clifford(), timed_aer(), timed_cliq(), timed_cliq_frun(), compact() (+18 more)

### Community 20 - "DESIGN.md"
Cohesion: 0.05
Nodes (38): Border Radius Scale, Brand & Accent, Breakpoints, Buttons, Cards & Containers, Collapsing Strategy, Colors, Components (+30 more)

### Community 21 - "braket.rs"
Cohesion: 0.16
Nodes (31): action(), api(), arn_region(), arns_give_their_region_and_encode_into_paths(), bucket(), cancel(), client_token(), client_tokens_are_32_hex_characters_and_differ() (+23 more)

### Community 22 - "run.py"
Cohesion: 0.09
Nodes (23): check_terms(), compare(), _header(), machine_info(), main(), median(), parse_cliq_expect(), parse_cliq_json() (+15 more)

### Community 23 - "vqe_extras_tests.rs"
Cohesion: 0.13
Nodes (31): uccsd_circuit(), circuit(), every_optimiser_finds_the_ground_state_of_a_small_problem(), fixture_file(), fixtures(), gates_with_the_same_name_share_a_knob(), graph_h(), hartree_fock_is_the_zero_point() (+23 more)

### Community 24 - "vqe.rs"
Cohesion: 0.11
Nodes (38): adjoint_gradient_matches_finite_differences_and_parameter_shift(), BRIGHT_GREEN, build_ansatz(), energy_is_variational_and_normalised(), knob_names_are_split_from_expressions(), finish(), fmt_e(), fmt_signed() (+30 more)

### Community 25 - "config.rs"
Cohesion: 0.11
Nodes (25): ALL, credentials_path(), Entry, file_too_open(), file_values(), get(), history(), history_path() (+17 more)

### Community 26 - "Provider"
Cohesion: 0.11
Nodes (24): Provider, Braket, Ibm, Ionq, cache_file(), cached_spec(), CATALOG, catalog_spec() (+16 more)

### Community 27 - "release.py"
Cohesion: 0.11
Nodes (49): branch_exists(), bump_lock(), fn(), bump_toml(), case_count(), changelog_section(), cmd_all(), cmd_dispatch() (+41 more)

### Community 28 - "Nav.tsx"
Cohesion: 0.07
Nodes (44): CommandPalette(), choose(), closed(), Item, PixelQ, Rect, rects, isMac (+36 more)

### Community 29 - "inspect.rs"
Cohesion: 0.15
Nodes (21): blurb(), COMMANDS, estimate(), explain(), KEYWORDS, lex(), numbers_keep_their_exponents_and_parameters_are_marked(), qlist() (+13 more)

### Community 30 - "combos.rs"
Cohesion: 0.22
Nodes (24): a_matrix_named_like_an_alias_wins(), bit_order_flips_compact_pauli_strings_in_every_mode(), busy_circuit(), close(), controlled_gate_alias_mistakes_are_explained(), controlled_gate_aliases_match_the_two_list_form(), controlled_gate_aliases_work_in_blocks_and_export(), counts_of() (+16 more)

### Community 31 - "extension.js"
Cohesion: 0.16
Nodes (25): backendArgs(), BACKENDS, commandLine(), DEVICES, quote(), reportArgs(), shellKind(), activate() (+17 more)

### Community 32 - "C"
Cohesion: 0.14
Nodes (19): check(), C, .ONE, .ZERO, cadd(), cconj(), cmul(), controlled_matrix() (+11 more)

### Community 33 - "sync.test.js"
Cohesion: 0.08
Nodes (21): here, repo, wasmPath, serverCommand(), root, assert, fs, ignore (+13 more)

### Community 34 - "numpy"
Cohesion: 0.10
Nodes (27): mat(), expectation(), probabilities(), run(), statevector(), test_bad_arguments(), test_bell_statevector_and_probabilities(), test_cliq_seed_env() (+19 more)

### Community 35 - "README.md"
Cohesion: 0.10
Nodes (18): Changes, Cite, Demo, Development, Editor tools, Features, Install, Learn quantum computing with CLIQ (+10 more)

### Community 36 - "Rng"
Cohesion: 0.17
Nodes (30): run_ops(), a_cutoff_alone_bounds_the_loss(), brickwork_source(), clifford_source(), feedback_blocks_run_on_both_backends(), general_source(), ghz_on_many_qubits(), Lcg (+22 more)

### Community 37 - "kernels.rs"
Cohesion: 0.21
Nodes (18): bit_positions(), dense(), dense_fused(), dense_k(), dense_pair(), dense_run(), dense_run_fma(), diagonal() (+10 more)

### Community 38 - "ionq.rs"
Cohesion: 0.23
Nodes (21): bad_states_are_errors(), base(), call(), cancel(), counts_add_up_to_the_shots(), devices(), estimate(), key() (+13 more)

### Community 39 - "observe.rs"
Cohesion: 0.19
Nodes (25): bell_state_correlations(), c(), close(), describe(), equal_magnitude_state_sums_without_drift(), errors_say_what_is_wrong(), ev(), expand_compact() (+17 more)

### Community 40 - "Importer"
Cohesion: 0.34
Nodes (3): Importer, push_block(), R

### Community 41 - "vqe_extras_reference.py"
Cohesion: 0.08
Nodes (10): cliq_order(), main(), excitations(), generator(), maxcut_h(), qaoa_state(), sector_ground(), to_sparse_pauli() (+2 more)

### Community 42 - "price.rs"
Cohesion: 0.15
Nodes (23): counts_line(), dry_json(), enrich(), estimate_for(), print_report(), request_json(), Counts, Prepared (+15 more)

### Community 43 - "Tableau"
Cohesion: 0.24
Nodes (3): ghz_stabilizers_and_expectations(), measuring_ghz_gives_equal_bits(), Tableau

### Community 44 - "CLIQ: a small language, statevector simulator and VQE runner for the command line"
Cohesion: 0.09
Nodes (21): 10. Availability, 1. Introduction, 2. The language, 3. Simulator, 4. Interactive prompt, 5. Noise, 6. VQE mode, 7. Validation (+13 more)

### Community 45 - "optim.rs"
Cohesion: 0.16
Nodes (21): cobyla(), cobyla_known_functions(), COBYLA_RHOBEG, COBYLA_RHOEND, dot(), himmel(), himmel_g(), invert() (+13 more)

### Community 46 - "qasm.rs"
Cohesion: 0.09
Nodes (21): Arg, Name, Phys, Bit, Fresh, Never, Unknown, Call (+13 more)

### Community 47 - "qasm/tests.rs"
Cohesion: 0.24
Nodes (19): export(), amps(), assert_same(), custom_and_legacy_gates_export_as_u(), export_of(), from_qiskit(), import(), import_err() (+11 more)

### Community 48 - "with"
Cohesion: 0.10
Nodes (20): jobs, paper, name, on, pull_request, push, workflow_dispatch, runs-on (+12 more)

### Community 49 - "Json"
Cohesion: 0.16
Nodes (10): Json, Arr, Bool, Null, Num, Obj, Str, Parser (+2 more)

### Community 50 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+12 more)

### Community 51 - "python/src/lib.rs"
Cohesion: 0.12
Nodes (17): backend_from(), cliq_to_qasm(), err(), Expect, expect_tuple(), expectation(), hamiltonian(), hardware() (+9 more)

### Community 52 - "Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)"
Cohesion: 0.10
Nodes (20): A1) Connect your Git repository (recommended), A2) Direct upload (no Git), B1) Deploy from source (no Dockerfile needed), B2) Deploy using a Dockerfile (manual container build), Connect website → API, Cost estimate (your usage: ~300 requests/day × 5s), Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API), Domain setup for the API (api.yourdomain.com) (+12 more)

### Community 53 - "web/package.json"
Cohesion: 0.14
Nodes (19): oxlint, @types/node, @types/react, @types/react-dom, typescript, vite, @vitejs/plugin-react, devDependencies (+11 more)

### Community 54 - "The CLIQ Walkthrough"
Cohesion: 0.11
Nodes (18): 11. Make your own gates: MATRIX, 12. Ask a question: ORACLE, 13. A shaky computer: NOISE, 15. When things go wrong: errors and warnings, 1. What is CLIQ?, 20. Tips, tricks and things to know, 21. Cheat sheet, 2. Quantum ideas in plain words (+10 more)

### Community 55 - "CLIQLang marketing site: plan"
Cohesion: 0.05
Nodes (40): 0. Ground truth: what exists today, 10. Performance budget, 11. Phased build order and estimates, 12. Deployment: GitHub Pages, 13. Risks, open questions and non-goals, 14. Sources, 1. Concept and voice, 2. Site map (+32 more)

### Community 56 - "npm-audit"
Cohesion: 0.06
Nodes (36): name, runs-on, steps, strategy, run, jobs, cargo-audit, npm-audit (+28 more)

### Community 57 - "api.rs"
Cohesion: 0.09
Nodes (27): cliq_to_qasm(), CommandOutput, convert(), default_seed(), diagnose(), Expectation, expectation(), hamiltonian() (+19 more)

### Community 58 - "Cond"
Cohesion: 0.31
Nodes (8): Cond, And, Never, Or, Term, CondParser, never_cond(), parse_cond()

### Community 59 - "tests/lsp.rs"
Cohesion: 0.23
Nodes (7): Client, cliq_files(), diagnostics_agree_with_the_cli_on_every_example(), handles_unicode_and_odd_text(), repo(), session_over_stdio(), survives_garbage_and_exits_nonzero_without_shutdown()

### Community 60 - "Releasing CLIQ"
Cohesion: 0.07
Nodes (24): Code of conduct, Adding a guide-book exercise or example, Build and test, Contributing to CLIQ, Pull requests, Report a bug or ask for a feature, 1. Before you start, 2. `scripts/release.sh prepare X.Y.Z` (+16 more)

### Community 61 - "prompt.rs"
Cohesion: 0.16
Nodes (18): main(), BOLD, CYAN, GREEN, paint(), choose_device(), command(), FILE_COMMANDS (+10 more)

### Community 62 - "cliq.run.extraArgs"
Cohesion: 0.12
Nodes (17): default, description, items, type, default, description, type, default (+9 more)

### Community 63 - "repository"
Cohesion: 0.12
Nodes (17): patterns, patterns, patterns, match, name, match, name, patterns (+9 more)

### Community 64 - "density.rs"
Cohesion: 0.23
Nodes (14): c(), expect(), MAX_QUBITS, noise_channels(), noiseless_circuits_stay_pure(), pauli_channel(), probabilities(), purity() (+6 more)

### Community 65 - "tools.rs"
Cohesion: 0.17
Nodes (19): run_json(), default_limits(), default_seed(), density_json(), error(), final_run(), flag_name(), FLAGS (+11 more)

### Community 66 - "react"
Cohesion: 0.17
Nodes (17): react, CompareBars(), Row, verdict(), fmtTime(), fmtValue(), Metric, METRICS (+9 more)

### Community 67 - "Result"
Cohesion: 0.12
Nodes (7): Result, _reverse_bits(), Term, python_blocks(), test_main_readme_example_runs(), test_quick_start_block_runs(), test_readme_values_in_comments_are_true()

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
Cohesion: 0.14
Nodes (21): bars(), esc(), fmt(), GATES, highlightLine(), hl, input(), paint() (+13 more)

### Community 73 - "stabilizer.rs"
Cohesion: 0.20
Nodes (17): clifford_images(), controlled(), dagger(), decompose(), Img, img_apply(), matmul(), pack() (+9 more)

### Community 74 - "components.json"
Cohesion: 0.09
Nodes (21): aliases, components, hooks, lib, ui, utils, iconLibrary, menuAccent (+13 more)

### Community 75 - "analyze"
Cohesion: 0.08
Nodes (26): name, permissions, runs-on, steps, strategy, jobs, analyze, language (+18 more)

### Community 76 - "fusion.rs"
Cohesion: 0.25
Nodes (12): apply(), apply_sub(), Block, controlled(), embed(), Fuser, Gate, gates() (+4 more)

### Community 77 - "ibm.rs"
Cohesion: 0.12
Nodes (36): backoff(), config(), config_quotes_everything_a_secret_or_body_can_hold(), curl_program(), curl_version(), curl_versions_are_read(), missing(), once() (+28 more)

### Community 78 - ".resolve"
Cohesion: 0.27
Nodes (11): BitCond, And, Const, Eq, Not, Or, Cnd, And (+3 more)

### Community 79 - "backends.rs"
Cohesion: 0.31
Nodes (14): a_non_clifford_gate_is_an_error_naming_the_line(), bit_order_and_expectations_agree_between_backends(), cliq_file(), count_keys(), field(), ghz(), mps_reports_truncation(), mps_runs_a_ghz_state_of_60_qubits_with_bond_dimension_two() (+6 more)

### Community 80 - "motion.ts"
Cohesion: 0.14
Nodes (16): gsap, Cursor(), measured(), PageMotion(), pile(), apply(), calm, listeners (+8 more)

### Community 81 - "shapes.ts"
Cohesion: 0.17
Nodes (17): INTRO, READING, Scene, SCENES, STAGED, bloch(), book(), drawn() (+9 more)

### Community 82 - "6. The CLIQ prompt: every command"
Cohesion: 0.14
Nodes (14): 6. The CLIQ prompt: every command, `draw`: a picture of your circuit, `expect <observable>`: the average of a measurement, Feeding commands from a file or a pipe, `forward` (`f`), `backward` (`b`) and `state`, `frun` and then `state`: the quick way, `help`, `recompile`: edit and try again without leaving (+6 more)

### Community 83 - "to_cliq"
Cohesion: 0.21
Nodes (11): lex(), mentions(), T, Id, Num, Phys, Str, Sym (+3 more)

### Community 84 - "is_ident"
Cohesion: 0.18
Nodes (14): defines_and_macros(), expand_macro(), is_ident(), is_word(), java_arithmetic_with_range(), java_parse_double(), java_simple_arithmetic(), Macro (+6 more)

### Community 85 - "helper.js"
Cohesion: 0.14
Nodes (15): assert, fs, test, cliqFiles(), { execFileSync }, fs, grammar(), onigLib (+7 more)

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

### Community 93 - "steps"
Cohesion: 0.07
Nodes (27): concurrency, cancel-in-progress, group, BEFORE, GH_TOKEN, TAG, jobs, tag (+19 more)

### Community 94 - "groups"
Cohesion: 0.10
Nodes (19): patterns, actions, python-crate-minor-and-patch, rust-minor-and-patch, vscode-minor-and-patch, wasm-minor-and-patch, web-minor-and-patch, update-types (+11 more)

### Community 95 - "1"
Cohesion: 0.18
Nodes (11): name, captures, match, captures, match, 1, captures, match (+3 more)

### Community 96 - "test"
Cohesion: 0.33
Nodes (6): run, test, shell, defaults, name, runs-on

### Community 97 - "pages.yml"
Cohesion: 0.22
Nodes (7): build.sh script, concurrency, cancel-in-progress, group, name, permissions, contents

### Community 98 - "lower.rs"
Cohesion: 0.05
Nodes (109): arity(), assert_close(), c(), cis(), fixed(), flat(), matrices_match_qiskit(), parametric() (+101 more)

### Community 99 - "make_logo.py"
Cohesion: 0.33
Nodes (5): iconA(), lockup(), png(), px(), svg()

### Community 100 - "__init__.py"
Cohesion: 0.07
Nodes (15): _circuit_cls(), from_cirq(), from_qiskit(), via_qasm(), to_qiskit(), Circuit, _circuit(), CliqError (+7 more)

### Community 101 - "14. Finding the lowest energy: VQE mode"
Cohesion: 0.20
Nodes (10): 14.1 The idea, 14.2 A first VQE, 14.3 Writing a Hamiltonian, 14.4 The results file, 14.5 Rules for VQE circuits, 14.6 Other optimisers and starting points, 14.7 Sharing a knob between gates, 14.8 Ready-made circuits: UCCSD and QAOA (+2 more)

### Community 102 - "publish"
Cohesion: 0.20
Nodes (10): name, url, publish, id-token, environment, if, name, needs (+2 more)

### Community 103 - "with"
Cohesion: 0.18
Nodes (11): with, args, command, manylinux, merge-multiple, name, path, python-version (+3 more)

### Community 104 - "python.yml"
Cohesion: 0.18
Nodes (10): env, CARGO_TERM_COLOR, name, on, pull_request, push, workflow_dispatch, permissions (+2 more)

### Community 105 - "wheels"
Cohesion: 0.22
Nodes (10): jobs, sdist, wheels, runs-on, steps, uses, name, needs (+2 more)

### Community 106 - "with"
Cohesion: 0.20
Nodes (10): with, args, command, manylinux, name, path, python-version, target (+2 more)

### Community 107 - "wasm/src/lib.rs"
Cohesion: 0.20
Nodes (15): bits(), check(), dealloc(), diagnose(), esc(), input(), list(), MAX_QUBITS (+7 more)

### Community 108 - "test_hardware.py"
Cohesion: 0.10
Nodes (19): Preflight, env(), ionq(), Mock, test_a_failed_job_raises(), test_an_invalid_circuit_is_not_submitted(), test_confirmation_is_required_even_for_the_free_simulator_and_for_wait_false(), test_job_without_a_circuit_needs_layout_for_results() (+11 more)

### Community 109 - "classify"
Cohesion: 0.18
Nodes (15): classify(), Kind, Generic, One, Phase, Swap, Two, Native (+7 more)

### Community 110 - "parametric"
Cohesion: 0.14
Nodes (25): angle_result(), angle_tokens(), angle_with(), angles(), Cx, cx_div(), cx_exp(), cx_ln() (+17 more)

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
Cohesion: 0.10
Nodes (20): 1. Hardcoded Database Credentials in Configuration, 2. Overly Permissive CORS Configuration, 3. System.out/System.err Redirection Without Thread Safety, 4. Arbitrary Code Execution via Web API, Code Review Report, Critical Issues (Must Fix Immediately), Current State, Directory Structure (+12 more)

### Community 115 - "19. Real quantum hardware"
Cohesion: 0.20
Nodes (10): 19.1 Look at the circuit first, 19.2 Check it for a device: `--dry-run`, 19.3 Sign in, 19.4 See the devices, 19.5 Run it, 19.6 Jobs, 19.6b The same commands at the `cliq>` prompt, 19.7 What CLIQ changes in your circuit (+2 more)

### Community 116 - "check_release.py"
Cohesion: 0.09
Nodes (29): at_tag(), check_bell(), doi(), minted(), recorded(), expected_archives(), expected_wheels(), fetch() (+21 more)

### Community 117 - "jobs"
Cohesion: 0.15
Nodes (12): if, name, runs-on, jobs, check-version, sdist, name, on (+4 more)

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
Cohesion: 0.20
Nodes (9): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, RUST_ANYTHING_VERSION, name, permissions (+1 more)

### Community 134 - "steps"
Cohesion: 0.32
Nodes (8): steps, TAG, steps, steps, env, name, run, uses

### Community 135 - "include"
Cohesion: 0.29
Nodes (7): manylinux, os, target, include, fail-fast, matrix, strategy

### Community 136 - "vercel.json"
Cohesion: 0.25
Nodes (7): buildCommand, framework, headers, installCommand, outputDirectory, redirects, $schema

### Community 137 - "Submitting CLIQ to JOSS, with a Zenodo DOI"
Cohesion: 0.29
Nodes (6): 0. Check eligibility first, 1. Finish the draft, 2. Turn on Zenodo archiving (once), 3. Make a release, 4. Submit (once eligible), Submitting CLIQ to JOSS, with a Zenodo DOI

### Community 138 - "re"
Cohesion: 0.17
Nodes (14): changelogs(), commands(), git(), main(), options(), python_api(), python_has(), read() (+6 more)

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
Cohesion: 0.40
Nodes (5): 18.1 VS Code, 18.2 Any editor: `cliq lsp`, 18.3 The browser playground, 18.4 The guide book and `cliq check`, 18. Editors, Python, and the guide book

### Community 147 - "cliq.tmLanguage.json"
Cohesion: 0.33
Nodes (5): fileTypes, name, patterns, $schema, scopeName

### Community 148 - "matrix"
Cohesion: 0.40
Nodes (6): os, python, fail-fast, matrix, strategy, strategy

### Community 149 - "About.tsx"
Cohesion: 0.11
Nodes (18): isStill(), Entry, Measure(), run(), Portrait(), tilt(), profiles, sample() (+10 more)

### Community 150 - ".oxlintrc.json"
Cohesion: 0.33
Nodes (5): plugins, rules, react/only-export-components, react/rules-of-hooks, $schema

### Community 151 - "Learn quantum circuits with CLIQ"
Cohesion: 0.40
Nodes (5): Contents, Conventions, Getting started, How to do an exercise, Learn quantum circuits with CLIQ

### Community 152 - "Low Priority Issues (Nice to Have)"
Cohesion: 0.40
Nodes (5): 19. Inconsistent Code Style, 20. Missing Package-Level Documentation, 21. Deprecated Method Usage Pattern, 22. Verbose State Printing, Low Priority Issues (Nice to Have)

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

### Community 159 - "Optimizer"
Cohesion: 0.16
Nodes (11): ALL, json_list(), json_num(), json_str(), Optimizer, Bfgs, Cobyla, Lbfgs (+3 more)

### Community 160 - "web/vercel.json"
Cohesion: 0.29
Nodes (6): buildCommand, framework, headers, outputDirectory, redirects, $schema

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

### Community 169 - "deploy"
Cohesion: 0.20
Nodes (10): environment, if, needs, permissions, runs-on, name, url, deploy (+2 more)

### Community 170 - "Fallback breakdown (265 of 1531 recorded cases still go to the jar)"
Cohesion: 0.50
Nodes (3): Fallback breakdown (265 of 1531 recorded cases still go to the jar), Status after ADR-039 and ADR-040, Status after ADR-041

### Community 171 - "Port map: my-maven-project"
Cohesion: 0.50
Nodes (3): Not ported yet, Port map: my-maven-project, Ports

### Community 172 - "CLIQ website"
Cohesion: 0.40
Nodes (4): CLIQ website, Colour: 60-30-10, Deploy, Motion

### Community 173 - "backend_qiskit_check.py"
Cohesion: 0.22
Nodes (10): check_mps(), check_stabilizer(), check_truncation(), clifford_circuit(), cliq(), general_circuit(), random_label(), check() (+2 more)

### Community 174 - "with"
Cohesion: 0.05
Nodes (61): defaults, runs-on, steps, strategy, defaults, runs-on, steps, run (+53 more)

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

### Community 181 - "gen-book.mjs"
Cohesion: 0.08
Nodes (21): fs, os, path, { runTests }, @tailwindcss/vite, @tailwindcss/vite@^4.3.5, book, chapters (+13 more)

### Community 182 - "with"
Cohesion: 0.29
Nodes (7): with, cache, cache-dependency-path, node-version, path, targets, workspaces

### Community 184 - "cliq"
Cohesion: 0.67
Nodes (3): cliq, cliq-python, cliq-wasm

### Community 185 - "Features.tsx"
Cohesion: 0.42
Nodes (11): Art(), BackendArt(), Box(), CasesArt(), ChaptersArt(), FormatsArt(), StepArt(), VqeArt() (+3 more)

### Community 199 - "steps"
Cohesion: 0.36
Nodes (10): steps, steps, steps, steps, id, if, name, run (+2 more)

### Community 200 - "dependencies"
Cohesion: 0.11
Nodes (18): @fontsource-variable/geist, @fontsource-variable/geist-mono, lenis, react-dom, react-markdown, remark-gfm, tw-animate-css, dependencies (+10 more)

### Community 201 - "publish"
Cohesion: 0.29
Nodes (7): publish, on, workflow_dispatch, default, description, type, inputs

### Community 202 - "Changelog"
Cohesion: 0.29
Nodes (7): 0.1.0, 0.2.0, 0.3.0, 0.4.0, 0.4.1, Changelog, Unreleased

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

### Community 207 - "Feature parity"
Cohesion: 0.29
Nodes (6): 1. Code: every surface that can have it, 2. Automation that has to follow, 3. When the change works: documentation, in this order, 4. Check before saying done, 5. Several changes at once, Feature parity

### Community 208 - "Changelog"
Cohesion: 0.29
Nodes (7): 1.0.0 and 0.1.0-preview, 2.0.0 (2026-12-10), 2.1.0 (2026-12-11), 2.2.0 (2026-12-12), 2.3.0 (2026-12-12), Changelog, Unreleased

### Community 209 - "vqe_extras.rs"
Cohesion: 0.22
Nodes (12): bad_options_are_errors_not_file_names(), cliq(), default_runs_write_the_json_they_always_wrote(), field(), H2, H2_FCI, h2_from_openfermion_reaches_fci_with_every_optimiser(), h2_run() (+4 more)

### Community 210 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 211 - "measurement.rs"
Cohesion: 0.27
Nodes (12): bad_observables_fail_with_a_reason(), BELL, cliq(), compact_strings_follow_the_bit_order(), expect_in_json_has_every_digit(), expect_prints_exact_values(), field(), json_reports_the_seed_it_used() (+4 more)

### Community 212 - ".op"
Cohesion: 0.36
Nodes (4): angle(), args(), Exporter, qubits()

### Community 213 - "hardware.py"
Cohesion: 0.07
Nodes (35): 2.4.0 (2026-12-22), ADR-064: hardware and helper commands in the Python package, _cli(), ConfirmationRequired, credentials(), device(), _device_args(), devices() (+27 more)

### Community 214 - "package"
Cohesion: 0.40
Nodes (5): package, file, name, outputs, runs-on

### Community 215 - "CLIQ for Python"
Cohesion: 0.20
Nodes (9): Bit order, CLIQ for Python, Example notebook, OpenQASM, Qiskit and Cirq, Quick start, Results, Tests (+1 more)

### Community 216 - "steps"
Cohesion: 0.40
Nodes (5): if, name, run, working-directory, steps

### Community 217 - "steps"
Cohesion: 0.20
Nodes (10): runs-on, steps, steps, jobs, build, id, name, run (+2 more)

### Community 218 - "gen-facts.mjs"
Cohesion: 0.15
Nodes (13): allCores, curves(), facts, here, names, need, oneThread, out (+5 more)

### Community 220 - "env"
Cohesion: 0.67
Nodes (3): GH_TOKEN, TAG, env

### Community 221 - "Performance Analysis"
Cohesion: 0.50
Nodes (4): Computational Complexity, Performance Analysis, Resource Utilization, Scalability Assessment

### Community 222 - "CLAUDE.md"
Cohesion: 0.50
Nodes (3): Feature parity, graphify, Releases

### Community 224 - "on"
Cohesion: 0.50
Nodes (4): on, push, workflow_dispatch, tags

### Community 225 - "After a release: is it really out?"
Cohesion: 0.29
Nodes (6): 1. Has the release finished?, 2. Run the check, 3. What a FAIL means, 4. What the script cannot see, 5. Report, After a release: is it really out?

### Community 226 - "Conclusion"
Cohesion: 0.50
Nodes (4): Conclusion, Final Thoughts, Recommended Action Plan, Summary of Key Findings

### Community 227 - "SplitText.tsx"
Cohesion: 0.18
Nodes (13): @gsap/react, @gsap/react@^2.1.2, DEFAULT_FROM, DEFAULT_TO, fontsAreLoaded(), getEffect(), Kick, Look (+5 more)

### Community 228 - ".__init__"
Cohesion: 0.52
Nodes (5): _body(), do_GET(), do_POST(), do_PUT(), _send()

### Community 230 - "steps"
Cohesion: 0.29
Nodes (10): steps, steps, GH_TOKEN, steps, env, id, name, run (+2 more)

### Community 231 - "with"
Cohesion: 0.22
Nodes (9): with, body_path, fetch-depth, files, generate_release_notes, merge-multiple, name, path (+1 more)

### Community 233 - "on"
Cohesion: 0.29
Nodes (7): on, pull_request, push, workflow_dispatch, paths, branches, paths

### Community 234 - "build"
Cohesion: 0.29
Nodes (7): defaults, name, needs, runs-on, run, build, shell

### Community 235 - "include"
Cohesion: 0.29
Nodes (7): strategy, label, os, target, include, fail-fast, matrix

### Community 236 - "publish"
Cohesion: 0.29
Nodes (7): publish, permissions, actions, contents, needs, permissions, runs-on

### Community 237 - "pytest"
Cohesion: 0.09
Nodes (29): 18.5 Python and Jupyter, _call(), hamiltonian(), maxcut(), SimResult, simulate(), uccsd(), vqe() (+21 more)

### Community 238 - "minimise_with"
Cohesion: 0.33
Nodes (8): Ansatz, bfgs(), Compiled, minimise(), minimise_on(), minimise_with(), Rng64, ValueAndGradient

### Community 239 - "Backend"
Cohesion: 0.33
Nodes (6): Backend, Density, Mps, Stabilizer, StateVector, JsonRequest

### Community 249 - "on"
Cohesion: 0.40
Nodes (5): on, pull_request, push, workflow_dispatch, branches

### Community 250 - "contributes"
Cohesion: 0.18
Nodes (11): contributes, commands, grammars, keybindings, languages, menus, snippets, walkthroughs (+3 more)

### Community 252 - "button.tsx"
Cohesion: 0.22
Nodes (8): @base-ui/react, class-variance-authority, cn, @base-ui/react@^1.10.0, class-variance-authority@^0.7.1, cn@^0.5.2, Button(), buttonVariants

### Community 253 - "plot.py"
Cohesion: 0.43
Nodes (3): main(), series(), timeouts()

### Community 254 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, gen-facts, lint, preview

### Community 255 - "shadcn"
Cohesion: 0.33
Nodes (4): shadcn, tailwindcss, shadcn@^4.24.1, tailwindcss@^4.3.5

## Knowledge Gaps
- **90 isolated node(s):** `One`, `Swap`, `Cu`, `GPhase`, `Swap` (+85 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1603 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **32 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `C` connect `C` to `native.rs`, `check.rs`, `.exec_with`, `Op`, `Rng`, `kernels.rs`, `observe.rs`, `Tableau`, `qasm.rs`, `api.rs`, `density.rs`, `tools.rs`, `stabilizer.rs`, `fusion.rs`, `lower.rs`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `parse_circuit()` (e.g. with `diagnose()` and `parse()`) actually correct?**
  _`parse_circuit()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **What connects `One`, `Swap`, `Cu` to the rest of the system?**
  _90 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hardware.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10656010656010656 - nodes in this community are weakly interconnected._
- **Why does `Op` connect `Op` to `native.rs`, `check.rs`, `draw.rs`, `.energy_and_gradient`, `.exec_with`, `backend.rs`, `session`, `C`, `Rng`, `qasm.rs`, `density.rs`, `stabilizer.rs`, `fusion.rs`, `is_ident`, `lower.rs`, `classify`, `Backend`, `.op`?**
  _High betweenness centrality (0.014) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Rng` (e.g. with `amps()` and `density_json()`) actually correct?**
  _`Rng` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `native.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03996003996003996 - nodes in this community are weakly interconnected._