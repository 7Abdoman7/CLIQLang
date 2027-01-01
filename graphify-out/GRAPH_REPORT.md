# Graph Report - CLIQ  (2027-01-01)

## Corpus Check
- 321 files · ~530,954 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 209 file(s) not represented in the graph (top: .cliq 142, .qasm 31, (none) 14)
- WARNING: 209 of 563 files seen (37%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 6165 nodes · 14642 edges · 312 communities (263 shown, 49 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 1017 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d70b3d91`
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
- run
- lower.rs
- CircuitDemo.tsx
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
- hardware.py
- config.rs
- Provider
- release.py
- .energy_and_gradient
- inspect.rs
- angle_tokens
- extension.js
- Mps
- sync.test.js
- Changelog
- README.md
- backend_tests.rs
- C
- ionq.rs
- observe.rs
- Importer
- numpy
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
- motion.ts
- components.json
- analyze
- fusion.rs
- http.rs
- .resolve
- backends.rs
- App.tsx
- backends.py
- 6. The CLIQ prompt: every command
- Mode
- share.test.mjs
- with
- Benchmark results: CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs
- CLIQ → Rust migration plan
- Rust migration plan: my-maven-project (Java)
- .expr_bp
- Groups and proposed decision
- VQE mode audit (Rust build)
- index.js
- wasm.test.mjs
- groups
- 1
- steps
- deploy
- hw/tests.rs
- make_logo.py
- __init__.py
- 14. Finding the lowest energy: VQE mode
- publish
- with
- python.yml
- wheels
- .command
- _call
- .__init__
- Job
- banner.rs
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
- native/noise.rs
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
- with
- bitstring
- constant
- function
- logic-word
- backend.rs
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
- backend.rs
- publish
- Changelog
- Z
- open-vsx
- marketplace
- with
- SimResult
- Changelog
- scripts
- contact_links
- build-test-other-os
- helper.js
- _json
- package
- Quick start
- HardwareError
- format
- gen-facts.mjs
- pull_request_template.md
- env
- Flow
- CLAUDE.md
- release.sh script
- 5. Section storyboard (copy + effects)
- contributes
- place_with
- 3. Design system
- .__init__
- minimise_with
- hardware
- Conclusion
- Op
- gen-book.mjs
- playwright-firefox
- 4. Your first program
- route.rs
- Bit
- Documentation Assessment
- Security Considerations
- The estimated price in US dollars, or None when it is unknown.
- Ansatz
- A job submitted to a provider. ``id`` is ``provider:id`` as ``cliq run`` prints…
- Polls until the job completes. Raises :class:`HardwareError` if it failed, was…
- The counts of a finished job. A job submitted from this computer needs no…
- Asks the provider to cancel the job; returns the command's confirmation line.
- tests/noise.rs
- A handle on a job by its id (``provider:id``), or ``"last"`` for the latest one…
- cmd_status
- Team rules
- stdio
- desktop-check/SKILL.md
- Program<'a>
- FUNDING.yml
- io.rs
- smoothScroll.ts
- vqe_with
- lines.rs
- Blk
- Chipped
- Program
- Kind
- main.js
- classify
- 13. A shaky computer: NOISE
- noisy.rs
- Optimizer
- knob
- bitstring
- diagram.rs
- native.rs
- Source
- Shape
- The test round
- load
- JobState
- Report
- Outcomes
- par.rs
- cliq
- CLIQ handover: media, marketing and videos (28 December 2026)
- Install.tsx
- Critical Issues (Must Fix Immediately)
- playwright-firefox
- Backend
- .add

## God Nodes (most connected - your core abstractions)
1. `Op` - 141 edges
2. `C` - 99 edges
3. `Decisions (ADRs)` - 78 edges
4. `parse_circuit()` - 73 edges
5. `Session<'_>` - 56 edges
6. `run()` - 50 edges
7. `parse_inner()` - 47 edges
8. `simulate()` - 46 edges
9. `Provider` - 45 edges
10. `Importer` - 43 edges

## Surprising Connections (you probably didn't know these)
- `What the noise does: `cliq noise`` --references--> `noise_report()`  [INFERRED]
  docs/WALKTHROUGH.md → python/cliq/__init__.py
- `Taking noise back out: `--mitigate`` --references--> `mitigate()`  [INFERRED]
  docs/WALKTHROUGH.md → python/cliq/__init__.py
- `Unreleased` --references--> `simulate()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `Unreleased` --references--> `vqe()`  [INFERRED]
  CHANGELOG.md → python/cliq/__init__.py
- `2.6.0 (2026-12-30)` --references--> `preflight()`  [INFERRED]
  CHANGELOG.md → python/cliq/hardware.py

## Import Cycles
- 1-file cycle: `my-maven-project/rust/app/src/native/hw/io.rs -> my-maven-project/rust/app/src/native/hw/io.rs`
- 2-file cycle: `python/cliq/__init__.py -> python/cliq/hardware.py -> python/cliq/__init__.py`
- 2-file cycle: `my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/route/files.rs -> my-maven-project/rust/app/src/native/route.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/optim.rs -> my-maven-project/rust/app/src/native/vqe.rs -> my-maven-project/rust/app/src/native/optim.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/hw/lower.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native/route/look.rs -> my-maven-project/rust/app/src/native/hw/lower.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native/hw/config.rs -> my-maven-project/rust/app/src/native/hw/mod.rs -> my-maven-project/rust/app/src/native/hw/config.rs`
- 2-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native.rs`
- 3-file cycle: `web/src/book/Book.tsx -> web/src/book/Prose.tsx -> web/src/book/data.ts -> web/src/book/Book.tsx`
- 3-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/gates.rs -> my-maven-project/rust/app/src/native.rs`
- 3-file cycle: `my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/route/look.rs -> my-maven-project/rust/app/src/native/hw/lower.rs`
- 3-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/channels.rs -> my-maven-project/rust/app/src/native.rs`
- 3-file cycle: `my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/tools.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/api.rs`
- 3-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native.rs`
- 3-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/chip_noise.rs -> my-maven-project/rust/app/src/native.rs`
- 4-file cycle: `my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/route/look.rs -> my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/api.rs`
- 4-file cycle: `my-maven-project/rust/app/src/native/hw/config.rs -> my-maven-project/rust/app/src/native/hw/mod.rs -> my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/hw/config.rs`
- 4-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/hw/lower.rs -> my-maven-project/rust/app/src/native.rs`
- 4-file cycle: `my-maven-project/rust/app/src/native/api.rs -> my-maven-project/rust/app/src/native/density.rs -> my-maven-project/rust/app/src/native/channels.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native/api.rs`
- 4-file cycle: `my-maven-project/rust/app/src/native.rs -> my-maven-project/rust/app/src/native/noise.rs -> my-maven-project/rust/app/src/native/channels.rs -> my-maven-project/rust/app/src/native/route.rs -> my-maven-project/rust/app/src/native.rs`

## Communities (312 total, 49 thin omitted)

### Community 0 - "hardware.rs"
Cohesion: 0.08
Nodes (80): a_failed_job_reports_its_reason_and_exits_nonzero(), a_paid_device_is_refused_at_the_prompt_without_yes_and_sent_with_it(), a_real_run_without_confirmation_is_refused_and_sends_nothing(), a_rejected_key_is_explained_without_echoing_it(), a_submit_is_never_retried(), an_unreachable_server_is_a_clear_error(), answering_no_at_the_prompt_sends_nothing(), bad_arguments_are_explained() (+72 more)

### Community 1 - "docs.rs"
Cohesion: 0.10
Nodes (47): a_matrix_named_like_an_alias_wins(), bit_order_flips_compact_pauli_strings_in_every_mode(), busy_circuit(), close(), controlled_gate_alias_mistakes_are_explained(), controlled_gate_aliases_match_the_two_list_form(), controlled_gate_aliases_work_in_blocks_and_export(), counts_of() (+39 more)

### Community 2 - "native.rs"
Cohesion: 0.10
Nodes (34): all_pairs(), below(), beside(), Chip, coupling(), file_word(), Folder, folder() (+26 more)

### Community 3 - "super"
Cohesion: 0.16
Nodes (21): banner(), colour_depths(), Depth, Ansi16, Ansi256, depth_follows_environment(), depth_from(), Mono (+13 more)

### Community 4 - "check.rs"
Cohesion: 0.08
Nodes (63): align(), basis(), bits_of(), book(), c(), Case, check_rules(), Cmp (+55 more)

### Community 5 - "Decisions (ADRs)"
Cohesion: 0.03
Nodes (75): ADR-001: Scope, ADR-002: Web API, ADR-003: Equivalence bar, ADR-004: Precision, ADR-005: Randomness, ADR-006: REPL, ADR-007: Numerics, ADR-008: Checkpoints and cutover (+67 more)

### Community 6 - "native/lsp.rs"
Cohesion: 0.07
Nodes (58): version(), at(), byte_of(), clean_file_has_no_diagnostics(), code_of(), completion(), completion_at_line_start_offers_gates_and_user_names(), completion_in_brackets_and_after_noise() (+50 more)

### Community 7 - "draw.rs"
Cohesion: 0.06
Nodes (53): a_matrix_named_swap_is_still_one_box(), a_matrix_on_several_qubits_is_one_box(), a_wide_gate_gets_a_segment_of_its_own(), block_and_loop_labels_are_written_out(), Builder, Cell, Col, color() (+45 more)

### Community 8 - "vqe.rs"
Cohesion: 0.22
Nodes (7): Kind, Ph, Rph, Rx, Ry, Rz, Sv

### Community 9 - "with"
Cohesion: 0.10
Nodes (33): Book(), markRead(), pass(), Contents(), exerciseCount, Bars(), Builder, Circuit() (+25 more)

### Community 10 - "run"
Cohesion: 0.24
Nodes (9): absolute_path(), draw_file(), fail(), report_parse_failure(), report_reload_failure(), vqe_options(), run(), StdinLines (+1 more)

### Community 11 - "lower.rs"
Cohesion: 0.15
Nodes (40): clifford_gates_are_told_from_the_rest(), is_clifford_1q(), angle(), as_isa(), as_named(), cis(), csqrt(), dagger() (+32 more)

### Community 12 - "CircuitDemo.tsx"
Cohesion: 0.09
Nodes (14): Builder(), BuilderHandle, ADR-0071, go(), base(), CheckResult, openCore(), call() (+6 more)

### Community 13 - "parse_inner"
Cohesion: 0.10
Nodes (55): angle_close(), block_end(), block_op(), check_depth(), close_kind(), collect_for_body(), cond_or_never(), expand_alias() (+47 more)

### Community 14 - "vscode/package.json"
Cohesion: 0.05
Nodes (46): activationEvents, bugs, url, categories, dependencies, vscode-languageclient@^9.0.1, description, devDependencies (+38 more)

### Community 15 - "Session<'_>"
Cohesion: 0.05
Nodes (50): Unreleased, _call(), check_routed(), _chip_text(), CliqError, _device(), expectation(), _file_of() (+42 more)

### Community 16 - "with"
Cohesion: 0.12
Nodes (16): env, CARGO_TERM_COLOR, publish, name, on, push, workflow_dispatch, permissions (+8 more)

### Community 17 - "cmd.rs"
Cohesion: 0.10
Nodes (42): COMMANDS, confirm(), counts_line(), device_detail(), devices(), dry_json(), enrich(), eprint_line() (+34 more)

### Community 18 - "chem.rs"
Cohesion: 0.14
Nodes (28): ANSATZ_USAGE, cmul(), Cx, Excitation, excitations(), fail(), generator(), hamiltonian_from_text() (+20 more)

### Community 19 - "json"
Cohesion: 0.06
Nodes (41): brickwork(), ghz(), qasm_head(), random_clifford(), timed_aer(), timed_cliq(), timed_cliq_frun(), main() (+33 more)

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
Cohesion: 0.10
Nodes (31): circuit(), every_optimiser_finds_the_ground_state_of_a_small_problem(), fixture_file(), fixtures(), gates_with_the_same_name_share_a_knob(), graph_h(), hartree_fock_is_the_zero_point(), Json (+23 more)

### Community 24 - "hardware.py"
Cohesion: 0.19
Nodes (21): adjoint_gradient_matches_finite_differences_and_parameter_shift(), build_ansatz(), check_noisy(), energy_is_variational_and_normalised(), finish(), fmt_signed(), ground_energy(), Hamiltonian (+13 more)

### Community 25 - "config.rs"
Cohesion: 0.16
Nodes (5): Result, _reverse_bits(), Term, test_no_shots(), test_subsets()

### Community 26 - "Provider"
Cohesion: 0.06
Nodes (50): mapping_puzzles_ask_for_the_fewest_swaps(), check_width(), deepest(), depth(), layout_for(), marked(), resolve(), a_bad_map_costs_more_than_a_good_one() (+42 more)

### Community 27 - "release.py"
Cohesion: 0.16
Nodes (36): branch_exists(), bump_lock(), fn(), bump_toml(), case_count(), changelog_section(), cmd_all(), cmd_dispatch() (+28 more)

### Community 28 - ".energy_and_gradient"
Cohesion: 0.15
Nodes (18): annotate(), determinant(), M4, Made, made_of(), notes(), off_bad(), on_chip() (+10 more)

### Community 29 - "inspect.rs"
Cohesion: 0.12
Nodes (25): blurb(), COMMANDS, doctor(), estimate(), explain(), is_gate_name(), KEYWORDS, lex() (+17 more)

### Community 30 - "angle_tokens"
Cohesion: 0.11
Nodes (24): Provider, Braket, Ibm, Ionq, Dialect, Braket, Std, Target (+16 more)

### Community 31 - "extension.js"
Cohesion: 0.08
Nodes (43): openBuilder(), backendArgs(), BACKENDS, commandLine(), DEVICES, MITIGATIONS, plain(), quote() (+35 more)

### Community 32 - "Mps"
Cohesion: 0.13
Nodes (18): C, .ONE, .ZERO, cadd(), cconj(), cmul(), controlled_matrix(), cscale() (+10 more)

### Community 33 - "sync.test.js"
Cohesion: 0.05
Nodes (43): examples, here, repo, wasmPath, files, fs, out, path (+35 more)

### Community 34 - "Changelog"
Cohesion: 0.29
Nodes (7): 1.0.0 and 0.1.0-preview, 2.0.0 (2026-12-10), 2.1.0 (2026-12-11), 2.2.0 (2026-12-12), 2.3.0 (2026-12-12), 2.5.0 (2026-12-25), Changelog

### Community 35 - "README.md"
Cohesion: 0.09
Nodes (20): Build a circuit by clicking, Changes, Cite, Demo, Development, Editor tools, Features, Install (+12 more)

### Community 36 - "backend_tests.rs"
Cohesion: 0.18
Nodes (29): run_ops(), a_cutoff_alone_bounds_the_loss(), brickwork_source(), clifford_source(), feedback_blocks_run_on_both_backends(), general_source(), ghz_on_many_qubits(), Lcg (+21 more)

### Community 37 - "C"
Cohesion: 0.21
Nodes (18): bit_positions(), dense(), dense_fused(), dense_k(), dense_pair(), dense_run(), dense_run_fma(), diagonal() (+10 more)

### Community 38 - "ionq.rs"
Cohesion: 0.24
Nodes (20): bad_states_are_errors(), base(), call(), cancel(), counts_add_up_to_the_shots(), devices(), estimate(), key() (+12 more)

### Community 39 - "observe.rs"
Cohesion: 0.19
Nodes (25): bell_state_correlations(), c(), close(), describe(), equal_magnitude_state_sums_without_drift(), errors_say_what_is_wrong(), ev(), expand_compact() (+17 more)

### Community 40 - "Importer"
Cohesion: 0.30
Nodes (4): err_on(), fits(), Importer, R

### Community 41 - "numpy"
Cohesion: 0.07
Nodes (14): cliq_order(), main(), excitations(), generator(), maxcut_h(), qaoa_state(), sector_ground(), to_sparse_pauli() (+6 more)

### Community 42 - "price.rs"
Cohesion: 0.22
Nodes (15): Counts, braket_prices_are_a_task_fee_plus_shots(), braket_shot_rate(), braket_sim_per_min(), BRAKET_TASK_FEE, counts(), dollars(), dollars_show_small_amounts() (+7 more)

### Community 43 - "Tableau"
Cohesion: 0.11
Nodes (20): clifford_images(), controlled(), dagger(), decompose(), ghz_stabilizers_and_expectations(), Img, img_apply(), matmul() (+12 more)

### Community 44 - "CLIQ: a small language, statevector simulator and VQE runner for the command line"
Cohesion: 0.09
Nodes (21): 10. Availability, 1. Introduction, 2. The language, 3. Simulator, 4. Interactive prompt, 5. Noise, 6. VQE mode, 7. Validation (+13 more)

### Community 45 - "optim.rs"
Cohesion: 0.24
Nodes (7): Client, cliq_files(), diagnostics_agree_with_the_cli_on_every_example(), handles_unicode_and_odd_text(), repo(), session_over_stdio(), survives_garbage_and_exits_nonzero_without_shutdown()

### Community 46 - "qasm.rs"
Cohesion: 0.09
Nodes (26): Applied, Bit, Fresh, Never, Unknown, BUILT_IN, CANONICAL, cliq_line() (+18 more)

### Community 47 - "qasm/tests.rs"
Cohesion: 0.11
Nodes (45): export(), a_long_chain_whose_arms_measure_its_bits_is_refused(), a_long_else_if_chain_runs_the_arm_that_holds(), a_repeated_else_if_condition_stays_the_first_arm(), amps(), assert_same(), custom_and_legacy_gates_export_as_u(), export_of() (+37 more)

### Community 48 - "with"
Cohesion: 0.10
Nodes (20): jobs, paper, name, on, pull_request, push, workflow_dispatch, runs-on (+12 more)

### Community 49 - "Rng"
Cohesion: 0.16
Nodes (10): Json, Arr, Bool, Null, Num, Obj, Str, Parser (+2 more)

### Community 50 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+12 more)

### Community 51 - "python/src/lib.rs"
Cohesion: 0.13
Nodes (25): backend_from(), beside(), cliq_to_qasm(), err(), Expect, expect_tuple(), expectation(), hamiltonian() (+17 more)

### Community 52 - "Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API)"
Cohesion: 0.10
Nodes (20): A1) Connect your Git repository (recommended), A2) Direct upload (no Git), B1) Deploy from source (no Dockerfile needed), B2) Deploy using a Dockerfile (manual container build), Connect website → API, Cost estimate (your usage: ~300 requests/day × 5s), Deployment Guide: Cloudflare Pages (Website) + Google Cloud Run (Spring Boot API), Domain setup for the API (api.yourdomain.com) (+12 more)

### Community 53 - "web/package.json"
Cohesion: 0.05
Nodes (56): @base-ui/react, class-variance-authority, cn, @fontsource-variable/geist, @fontsource-variable/geist-mono, @gsap/react, lenis, oxlint (+48 more)

### Community 54 - "The CLIQ Walkthrough"
Cohesion: 0.13
Nodes (15): 11. Make your own gates: MATRIX, 12. Ask a question: ORACLE, 15. When things go wrong: errors and warnings, 1. What is CLIQ?, 20. Tips, tricks and things to know, 21. Cheat sheet, 2. Quantum ideas in plain words, 4.1 A quantum coin (+7 more)

### Community 55 - "CLIQLang marketing site: plan"
Cohesion: 0.05
Nodes (40): 0. Ground truth: what exists today, 10. Performance budget, 11. Phased build order and estimates, 12. Deployment: GitHub Pages, 13. Risks, open questions and non-goals, 14. Sources, 1. Concept and voice, 2. Site map (+32 more)

### Community 56 - "npm-audit"
Cohesion: 0.06
Nodes (36): name, runs-on, steps, strategy, run, jobs, cargo-audit, npm-audit (+28 more)

### Community 57 - "api.rs"
Cohesion: 0.07
Nodes (22): CommandOutput, CompareRow, convert(), default_seed(), Expectation, expectation(), hardware(), HARDWARE_COMMANDS (+14 more)

### Community 58 - "Cond"
Cohesion: 0.24
Nodes (11): Cond, And, Never, cond_op(), Or, Term, conditions_parse_and_evaluate(), CondOp (+3 more)

### Community 59 - "Mat2"
Cohesion: 0.31
Nodes (14): a_non_clifford_gate_is_an_error_naming_the_line(), bit_order_and_expectations_agree_between_backends(), cliq_file(), count_keys(), field(), ghz(), mps_reports_truncation(), mps_runs_a_ghz_state_of_60_qubits_with_bond_dimension_two() (+6 more)

### Community 60 - "Releasing CLIQ"
Cohesion: 0.07
Nodes (24): Code of conduct, Adding a guide-book exercise or example, Build and test, Contributing to CLIQ, Pull requests, Report a bug or ask for a feature, 1. Before you start, 2. `scripts/release.sh prepare X.Y.Z` (+16 more)

### Community 61 - "__init__.py"
Cohesion: 0.15
Nodes (18): main(), quiet_on_closed_pipe(), BOLD, CYAN, GREEN, choose_device(), command(), FILE_COMMANDS (+10 more)

### Community 62 - "contributes"
Cohesion: 0.07
Nodes (27): default, description, type, default, description, type, default, description (+19 more)

### Community 63 - "repository"
Cohesion: 0.09
Nodes (23): patterns, match, name, patterns, match, name, patterns, match (+15 more)

### Community 64 - "density.rs"
Cohesion: 0.09
Nodes (23): exec(), flush_output(), fmt_f(), fusion_matches_gate_by_gate(), highlight(), info(), is_loop_control_gate(), java_double() (+15 more)

### Community 65 - "Optimizer"
Cohesion: 0.12
Nodes (23): default_limits(), tally(), default_seed(), density_json(), error(), final_run(), flag_name(), FLAGS (+15 more)

### Community 66 - "Circuit"
Cohesion: 0.17
Nodes (17): react, CompareBars(), Row, verdict(), fmtTime(), fmtValue(), Metric, METRICS (+9 more)

### Community 67 - "Result"
Cohesion: 0.09
Nodes (26): 2.6.0 (2026-12-30), _File, chips(), CompareRow, mapping(), Mapping, MapStep, test_a_better_map_costs_fewer_swaps() (+18 more)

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
Cohesion: 0.16
Nodes (22): bit_name(), c(), chip_errors(), damping(), end_bits(), expect(), joint(), MAX_QUBITS (+14 more)

### Community 73 - "motion.ts"
Cohesion: 0.11
Nodes (23): CommandPalette(), choose(), closed(), Item, PixelQ, Rect, rects, apply() (+15 more)

### Community 74 - "components.json"
Cohesion: 0.09
Nodes (21): aliases, components, hooks, lib, ui, utils, iconLibrary, menuAccent (+13 more)

### Community 75 - "analyze"
Cohesion: 0.08
Nodes (26): name, permissions, runs-on, steps, strategy, jobs, analyze, language (+18 more)

### Community 76 - "fusion.rs"
Cohesion: 0.07
Nodes (41): Node, open(), settle(), ABOUT, button(), createBuilder(), apply(), arm() (+33 more)

### Community 77 - "http.rs"
Cohesion: 0.24
Nodes (22): API_VERSION, authed(), base(), call(), cancel(), devices(), explain(), form_encode() (+14 more)

### Community 78 - ".resolve"
Cohesion: 0.17
Nodes (21): Arm, asked(), BitCond, And, Const, Eq, Not, Or (+13 more)

### Community 79 - "backends.rs"
Cohesion: 0.12
Nodes (27): a_chip_line_is_followed_for_a_call_that_names_its_file(), a_chip_line_stays_in_its_folder_and_shows_nothing_of_a_file(), a_device_string_keeps_numbers_as_its_file_does(), a_link_cannot_lead_a_chip_line_out_of_the_folder(), a_routed_program_is_counted_and_checked(), a_saved_layout_keeps_off_the_circuits_own_chip_file(), a_wide_circuit_opens_without_a_state(), a_wide_circuit_says_what_is_wrong_with_its_chip() (+19 more)

### Community 80 - "App.tsx"
Cohesion: 0.09
Nodes (34): gsap, gsap@^3.15.1, App(), Cursor(), measured(), isMac, Nav(), PageMotion() (+26 more)

### Community 81 - "backends.py"
Cohesion: 0.16
Nodes (18): INTRO, QuantumField(), READING, Scene, SCENES, STAGED, bloch(), book() (+10 more)

### Community 82 - "6. The CLIQ prompt: every command"
Cohesion: 0.13
Nodes (15): 6. The CLIQ prompt: every command, `draw`: a picture of your circuit, `expect <observable>`: the average of a measurement, Feeding commands from a file or a pipe, `forward` (`f`), `backward` (`b`) and `state`, `frun` and then `state`: the quick way, `help`, `recompile`: edit and try again without leaving (+7 more)

### Community 83 - "Mode"
Cohesion: 0.50
Nodes (4): Mode, Marked, Physical, Quiet

### Community 84 - "share.test.mjs"
Cohesion: 0.53
Nodes (4): readDraft(), count(), decodeShare(), encodeShare()

### Community 85 - "with"
Cohesion: 0.05
Nodes (41): build.sh script, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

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
Cohesion: 0.15
Nodes (17): Arg, Name, Phys, Call, E, Bin, Call, Neg (+9 more)

### Community 90 - "Groups and proposed decision"
Cohesion: 0.15
Nodes (12): A. Scratch programs (not part of the product) (4 export), B. Web server (`CliqWebApplication`) (1 export), C. Benchmarks, demos, optimizer scaffolding (50 export), D. VQE internals replaced by the rebuilt VQE (ADR-016) (36 export), E. Engine library internals (Complex, Vect, Matrix*, Mathlib, QuantumState/Gate/Operations/Measurement/Decoherence, LOG, Oracle*, ComplexArray, ExpressionParser) (84 export), Exact ids, F. Error paths (62), G. ColorUtils, Main.main (17 export) (+4 more)

### Community 91 - "VQE mode audit (Rust build)"
Cohesion: 0.17
Nodes (12): 1. Summary, 2. How it was checked, 3. Correctness results, 4.1 Fixed (with tests, commits `80554f6`, `3e6cc18`), 4.2 Open (not changed; decisions or minor), 4. Issues found, 5.1 Qubits, 5.2 Full runs, before and after (+4 more)

### Community 92 - "index.js"
Cohesion: 0.17
Nodes (7): assert, fs, path, sleep(), tests, until(), vscode

### Community 93 - "wasm.test.mjs"
Cohesion: 0.07
Nodes (27): concurrency, cancel-in-progress, group, BEFORE, GH_TOKEN, TAG, jobs, tag (+19 more)

### Community 94 - "groups"
Cohesion: 0.09
Nodes (21): patterns, actions, mac-build-tools, python-crate-minor-and-patch, rust-minor-and-patch, vscode-minor-and-patch, wasm-minor-and-patch, web-minor-and-patch (+13 more)

### Community 95 - "1"
Cohesion: 0.12
Nodes (16): captures, match, captures, match, 1, captures, match, captures (+8 more)

### Community 96 - "steps"
Cohesion: 0.08
Nodes (34): Graph, distances(), fewest(), fill_near(), interactions(), best(), bump(), Distances (+26 more)

### Community 97 - "deploy"
Cohesion: 0.23
Nodes (7): connected(), for_each_group(), Applied, check(), chip_file(), json(), text()

### Community 98 - "hw/tests.rs"
Cohesion: 0.12
Nodes (35): all_to_all(), lower(), Lowered, merge(), place(), prepare(), prepare_with(), a_chain_fits_a_line_with_no_swaps_and_a_triangle_does_not() (+27 more)

### Community 99 - "make_logo.py"
Cohesion: 0.33
Nodes (5): iconA(), lockup(), png(), px(), svg()

### Community 100 - "__init__.py"
Cohesion: 0.08
Nodes (58): wasmPath, bars(), change(), chipNames, depends(), drawBoard(), esc(), fmt() (+50 more)

### Community 101 - "14. Finding the lowest energy: VQE mode"
Cohesion: 0.18
Nodes (11): 14.10 Hamiltonians from OpenFermion, 14.1 The idea, 14.2 A first VQE, 14.3 Writing a Hamiltonian, 14.4 The results file, 14.5 Rules for VQE circuits, 14.6 Noisy VQE, 14.7 Other optimisers and starting points (+3 more)

### Community 102 - "publish"
Cohesion: 0.20
Nodes (10): name, url, publish, id-token, environment, if, name, needs (+2 more)

### Community 103 - "with"
Cohesion: 0.18
Nodes (11): with, args, command, manylinux, merge-multiple, name, path, python-version (+3 more)

### Community 104 - "python.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, name, on, pull_request (+5 more)

### Community 105 - "wheels"
Cohesion: 0.14
Nodes (21): sdist, steps, runs-on, steps, if, name, run, uses (+13 more)

### Community 106 - ".command"
Cohesion: 0.22
Nodes (12): Board, Circuit, on_screen(), Pins, All, Auto, Text, Reply (+4 more)

### Community 107 - "_call"
Cohesion: 0.14
Nodes (31): a_closed_pipe_ends_the_session(), answers(), answers_from(), back_after_frun_undoes_one_gate(), back_counts_the_passes_of_a_while_down(), back_from_20_qubits_changes_nothing(), back_keeps_a_bounded_number_of_states(), back_over_a_measurement_forgets_its_bit() (+23 more)

### Community 108 - ".__init__"
Cohesion: 0.31
Nodes (7): env(), ionq(), _body(), do_GET(), do_POST(), do_PUT(), _send()

### Community 109 - "Job"
Cohesion: 0.14
Nodes (8): blank_op(), cancel_next_to_swaps(), cx_of(), groups(), is_gate(), Router, Upcoming, upto()

### Community 110 - "banner.rs"
Cohesion: 0.11
Nodes (23): ALL, credentials_path(), Entry, file_too_open(), file_values(), get(), history(), history_path() (+15 more)

### Community 111 - "5. Entanglement"
Cohesion: 0.22
Nodes (9): 5.1 Controlled gates, 5.2 A Bell pair, 5.3 What makes a state entangled, 5.4 More entanglement, 5.5 SWAP, 5. Entanglement, Exercises, Going further: a thousand qubits (+1 more)

### Community 112 - "10. Noise and error correction"
Cohesion: 0.15
Nodes (13): 10.1 Kinds of noise, 10.2 The idea of a code: repetition, 10.3 Finding the error without looking at the data, 10.4 Phase flips, 10.5 Numbers from a real chip, 10.6 Taking noise back out, 10.7 The real thing, 10. Noise and error correction (+5 more)

### Community 113 - "Medium Priority Issues (Should Address)"
Cohesion: 0.22
Nodes (9): 11. Exception Handling via String Matching, 12. Large File Size for CliqExecutor, 13. Inconsistent Error Messages, 14. Test Files Not Using JUnit Annotations, 15. COBYLA Optimizer Simplified Implementation, 16. Missing Null Checks in Quantum Operations, 17. Magic Numbers in Configuration, 18. Bug in subtractArray Method (+1 more)

### Community 114 - "Code Review Report"
Cohesion: 0.11
Nodes (19): Code Review Report, Conclusion, Current State, Directory Structure, Documentation Assessment, Documentation Needs, Executive Summary, Final Thoughts (+11 more)

### Community 115 - "19. Real quantum hardware"
Cohesion: 0.18
Nodes (11): 19.1 Look at the circuit first, 19.2 Check it for a device: `--dry-run`, 19.3 Sign in, 19.4 See the devices, 19.5 Run it, 19.6 Jobs, 19.6b The same commands at the `cliq>` prompt, 19.7 What CLIQ changes in your circuit (+3 more)

### Community 116 - "backend_qiskit_check.py"
Cohesion: 0.10
Nodes (26): at_tag(), check_bell(), doi(), minted(), recorded(), expected_archives(), expected_wheels(), fetch() (+18 more)

### Community 117 - "jobs"
Cohesion: 0.15
Nodes (12): if, name, runs-on, jobs, check-version, sdist, name, on (+4 more)

### Community 118 - "par.rs"
Cohesion: 0.05
Nodes (57): 2.4.0 (2026-12-22), 18.5 Python and Jupyter, ADR-064: hardware and helper commands in the Python package, _cli(), ConfirmationRequired, credentials(), device(), _device_args() (+49 more)

### Community 119 - "1. Qubits and the X gate"
Cohesion: 0.25
Nodes (8): 1.1 Bits and qubits, 1.2 Your first circuit, 1.3 Several qubits, 1.4 Gates are reversible, 1.5 How the exercises work, 1. Qubits and the X gate, Exercises, Summary

### Community 120 - "3. Phase and rotations"
Cohesion: 0.25
Nodes (8): 3.1 Phase gates, 3.2 Global and relative phase, 3.3 The Bloch sphere picture, 3.4 Rotation gates, 3.5 Changing basis, 3. Phase and rotations, Exercises, Summary

### Community 121 - "11. VQE: finding the lowest energy"
Cohesion: 0.22
Nodes (9): 11.1 Energy as a measurement, 11.2 The variational idea, 11.3 VQE in CLIQ, 11.4 The hydrogen molecule, 11.5 VQE on a noisy machine, 11. VQE: finding the lowest energy, Exercises, Summary (+1 more)

### Community 122 - "2"
Cohesion: 0.67
Nodes (3): captures, match, macro

### Community 123 - "3"
Cohesion: 0.12
Nodes (21): name, name, name, 2, 3, 4, captures, match (+13 more)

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
Cohesion: 0.27
Nodes (11): steps, TAG, TARGET, steps, steps, env, if, name (+3 more)

### Community 135 - "include"
Cohesion: 0.20
Nodes (10): manylinux, os, target, wheels, include, fail-fast, matrix, name (+2 more)

### Community 136 - "classify"
Cohesion: 0.25
Nodes (7): buildCommand, framework, headers, installCommand, outputDirectory, redirects, $schema

### Community 137 - "Submitting CLIQ to JOSS, with a Zenodo DOI"
Cohesion: 0.29
Nodes (6): 0. Check eligibility first, 1. Finish the draft, 2. Turn on Zenodo archiving (once), 3. Make a release, 4. Submit (once eligible), Submitting CLIQ to JOSS, with a Zenodo DOI

### Community 138 - "re"
Cohesion: 0.18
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

### Community 148 - "native/noise.rs"
Cohesion: 0.08
Nodes (20): ALIASES, Channel, block_lines(), Gate, is_routing(), MAX_CHANNELS, MAX_FILE, MAX_RULES (+12 more)

### Community 149 - "Scope"
Cohesion: 0.07
Nodes (31): ADR-067: wrong results, round 3: noise on every qubit of a gate, real amplitude damping, counts over a program's own bits, _circuit_cls(), from_cirq(), from_qiskit(), to_qiskit(), Circuit, _circuit(), from_qasm() (+23 more)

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
Cohesion: 0.16
Nodes (13): items, type, a_long_chain_joins_into_a_shallow_tree_in_order(), control_characters_are_written_out(), depth_counts_what_recurses_and_nothing_else(), join_all(), MAX_BLOCK_DEPTH, MAX_EXPR_DEPTH (+5 more)

### Community 154 - "8. Measuring, and making decisions"
Cohesion: 0.40
Nodes (5): 8.1 `MEASURE`, 8.2 `if`: do something only when a measurement says so, 8.3 Bigger conditions, 8.4 `while`: repeat as long as something is true, 8. Measuring, and making decisions

### Community 155 - "captures"
Cohesion: 0.10
Nodes (19): check_fits(), check_pins(), Chip, Design, heavy_hex(), keyword(), known(), labels() (+11 more)

### Community 156 - "include"
Cohesion: 0.13
Nodes (25): VqeNoise, a_measurement_and_a_block_are_noisy_on_both_backends(), a_noisy_seed_repeats_and_small_seeds_differ(), a_readout_near_half_is_called_meaningless(), a_wide_noisy_circuit_runs_on_both_backends(), chip_noise_on_mps_follows_the_density_matrix(), CLIFFORD, damping_and_channels_on_mps_follow_the_density_matrix() (+17 more)

### Community 157 - "Blk"
Cohesion: 0.15
Nodes (19): blocks(), command(), counted(), default_shots(), DEFAULT_SHOTS, FULL_SHOTS_QUBITS, hellinger(), LISTED (+11 more)

### Community 158 - "Faster simulation: plan"
Cohesion: 0.40
Nodes (4): Faster simulation: plan, Status, Steps, in order, What the fast simulators do

### Community 159 - "CLIQ for Python"
Cohesion: 0.09
Nodes (27): BRIGHT_GREEN, dagger(), knob_names_are_split_from_expressions(), fixed_matrix(), ground(), hamiltonian_edge_cases(), hamiltonian_syntax(), json_list() (+19 more)

### Community 160 - "scripts"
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
Cohesion: 0.28
Nodes (17): arity(), assert_close(), c(), cis(), fixed(), flat(), matrices_match_qiskit(), parametric() (+9 more)

### Community 169 - "on"
Cohesion: 0.12
Nodes (7): Circuit, Noise, .NONE, noisy_swaps(), quiet_swaps(), Channel, Size

### Community 170 - "Fallback breakdown (265 of 1531 recorded cases still go to the jar)"
Cohesion: 0.50
Nodes (3): Fallback breakdown (265 of 1531 recorded cases still go to the jar), Status after ADR-039 and ADR-040, Status after ADR-041

### Community 171 - "Port map: my-maven-project"
Cohesion: 0.50
Nodes (3): Not ported yet, Port map: my-maven-project, Ports

### Community 172 - "React + TypeScript + Vite"
Cohesion: 0.40
Nodes (4): CLIQ website, Colour: 60-30-10, Deploy, Motion

### Community 173 - "run"
Cohesion: 0.12
Nodes (20): BROKEN, BUNDLED, bundled(), Calibration, date_ok(), every_bundled_chip_reads(), FIELDS, hostile_text_is_refused_with_words() (+12 more)

### Community 174 - "with"
Cohesion: 0.05
Nodes (61): defaults, runs-on, steps, strategy, defaults, runs-on, steps, run (+53 more)

### Community 175 - "bitstring"
Cohesion: 0.26
Nodes (12): bad_options_are_errors_not_file_names(), cliq(), default_runs_write_the_json_they_always_wrote(), field(), H2, H2_FCI, h2_from_openfermion_reaches_fci_with_every_optimiser(), h2_run() (+4 more)

### Community 176 - "constant"
Cohesion: 0.15
Nodes (13): jobs, mac-files, test-mac, wheels, name, runs-on, name, needs (+5 more)

### Community 177 - "function"
Cohesion: 0.14
Nodes (13): About(), Entry, Measure(), run(), Portrait(), tilt(), profiles, sample() (+5 more)

### Community 178 - "logic-word"
Cohesion: 0.67
Nodes (3): match, name, logic-word

### Community 179 - "backend.rs"
Cohesion: 0.17
Nodes (19): bitstring(), Done, drive(), dynamic(), expect_json(), Kind, Mps, Stabilizer (+11 more)

### Community 180 - "statement-keyword"
Cohesion: 0.21
Nodes (10): Answer, joined(), MOST_CHECKS, MOST_CHIP, MOST_GATES, MOST_NODES, MOST_STARTS, Node (+2 more)

### Community 181 - "sdist"
Cohesion: 0.17
Nodes (12): name, 1, begin, beginCaptures, end, patterns, begin, beginCaptures (+4 more)

### Community 182 - "steps"
Cohesion: 0.23
Nodes (24): a_kraus_channel_is_applied_as_written(), a_line_cut_by_a_swap_has_the_control_noise_once(), a_time_for_qubits_no_gate_is_on_warns(), ALL, an_unused_feature_changes_nothing(), chance(), cliq(), DECAY (+16 more)

### Community 184 - "cliq"
Cohesion: 0.67
Nodes (3): cliq, cliq-python, cliq-wasm

### Community 185 - "build.sh"
Cohesion: 0.11
Nodes (40): lucide-react, notes, Probabilities(), Tally(), Art(), BackendArt(), Box(), CasesArt() (+32 more)

### Community 199 - "steps"
Cohesion: 0.36
Nodes (10): steps, steps, steps, steps, id, if, name, run (+2 more)

### Community 200 - "backend.rs"
Cohesion: 0.20
Nodes (12): manylinux, os, python, target, include, os, python, fail-fast (+4 more)

### Community 201 - "publish"
Cohesion: 0.29
Nodes (7): publish, on, workflow_dispatch, default, description, type, inputs

### Community 202 - "Changelog"
Cohesion: 0.22
Nodes (9): 0.1.0, 0.2.0, 0.3.0, 0.4.0, 0.4.1, 0.4.2, 0.5.0, Changelog (+1 more)

### Community 203 - "Z"
Cohesion: 0.28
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

### Community 207 - "SimResult"
Cohesion: 0.29
Nodes (6): 1. Code: every surface that can have it, 2. Automation that has to follow, 3. When the change works: documentation, in this order, 4. Check before saying done, 5. Several changes at once, Feature parity

### Community 208 - "Changelog"
Cohesion: 0.30
Nodes (13): a_chip_on_the_command_line_is_the_same_noise(), a_folder_named_like_a_chip_does_not_hide_the_chip(), a_wide_circuit_gets_fewer_shots_by_default_and_is_told_so(), Dir, known_three_qubit_gates_and_measurements_run(), map_save_adds_the_map_line_when_the_chip_comes_from_the_noise(), mistakes_are_named(), near() (+5 more)

### Community 209 - "scripts"
Cohesion: 0.10
Nodes (26): createPanel(), ask(), handle(), history(), run(), scheduleRun(), showMark(), { execFile } (+18 more)

### Community 210 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 211 - "build-test-other-os"
Cohesion: 0.16
Nodes (27): bits(), check(), chips(), diagnose(), diagram(), diagram_edit(), diagram_palette(), diagram_prefix() (+19 more)

### Community 212 - "helper.js"
Cohesion: 0.36
Nodes (4): angle(), args(), Exporter, qubits()

### Community 213 - "_json"
Cohesion: 0.16
Nodes (21): cobyla(), cobyla_known_functions(), COBYLA_RHOBEG, COBYLA_RHOEND, dot(), himmel(), himmel_g(), invert() (+13 more)

### Community 214 - "package"
Cohesion: 0.40
Nodes (5): package, file, name, outputs, runs-on

### Community 215 - "Quick start"
Cohesion: 0.27
Nodes (12): bad_observables_fail_with_a_reason(), BELL, cliq(), compact_strings_follow_the_bit_order(), expect_in_json_has_every_digit(), expect_prints_exact_values(), field(), json_reports_the_seed_it_used() (+4 more)

### Community 216 - "HardwareError"
Cohesion: 0.21
Nodes (22): a_block_and_a_file(), a_copied_circuit_reads_beside_the_original(), a_kind_without_equals_is_an_error(), a_noise_file_error_repeats_none_of_the_file(), a_noise_file_is_read_no_further_than_its_limit(), a_noise_from_line_stays_in_its_folder(), a_seed_without_noise_gives_what_it_always_gave(), certain() (+14 more)

### Community 217 - "format"
Cohesion: 0.27
Nodes (8): lex(), T, Id, Num, Phys, Str, Sym, Tok

### Community 218 - "gen-facts.mjs"
Cohesion: 0.15
Nodes (13): allCores, curves(), facts, here, names, need, oneThread, out (+5 more)

### Community 220 - "env"
Cohesion: 0.67
Nodes (3): GH_TOKEN, TAG, env

### Community 221 - "Flow"
Cohesion: 0.50
Nodes (4): Computational Complexity, Performance Analysis, Resource Utilization, Scalability Assessment

### Community 222 - "CLAUDE.md"
Cohesion: 0.40
Nodes (4): Feature parity, graphify, Releases, The team

### Community 224 - "5. Section storyboard (copy + effects)"
Cohesion: 0.09
Nodes (6): Backend, .DAMPS, MpsBackend, .DAMPS, Stabilizer, .DAMPS

### Community 225 - "contributes"
Cohesion: 0.29
Nodes (6): 1. Has the release finished?, 2. Run the check, 3. What a FAIL means, 4. What the script cannot see, 5. Report, After a release: is it really out?

### Community 226 - "place_with"
Cohesion: 0.22
Nodes (13): count(), cx_to_cz(), embed(), Emitted, greedy(), HOp, Cx, Cz (+5 more)

### Community 227 - "3. Design system"
Cohesion: 0.21
Nodes (11): DEFAULT_FROM, DEFAULT_TO, fontsAreLoaded(), getEffect(), Kick, Look, SplitText(), SplitTextEffect (+3 more)

### Community 228 - ".__init__"
Cohesion: 0.22
Nodes (9): BRISBANE, FEZ, IBM, KINGSTON, Map, MARRAKESH, PITTSBURGH, SNAPSHOT (+1 more)

### Community 229 - "minimise_with"
Cohesion: 0.16
Nodes (23): combine(), dagger(), DEFAULT_SHOTS, describe(), Estimate, estimate(), folded(), inverse() (+15 more)

### Community 230 - "hardware"
Cohesion: 0.13
Nodes (20): steps, steps, GH_TOKEN, steps, env, id, if, name (+12 more)

### Community 231 - "Conclusion"
Cohesion: 0.10
Nodes (5): @builder/builder.js, Builder, Diagram, DiagramEdit, Palette

### Community 232 - "Op"
Cohesion: 0.10
Nodes (22): groups(), idle_chance(), idle_layers_compose(), is_routing_step(), MAX_OPERATORS, parse_time(), qubits_of(), relaxation() (+14 more)

### Community 233 - "gen-book.mjs"
Cohesion: 0.12
Nodes (15): book, chapters, exercisesOf(), out, outline, read(), slugify(), split() (+7 more)

### Community 234 - "playwright-firefox"
Cohesion: 0.18
Nodes (11): defaults, name, needs, runs-on, name, runs-on, run, jobs (+3 more)

### Community 235 - "4. Your first program"
Cohesion: 0.29
Nodes (7): strategy, label, os, target, include, fail-fast, matrix

### Community 236 - "route.rs"
Cohesion: 0.08
Nodes (53): Args, run(), Ask, ask(), cheapest(), chips(), Choice, choose() (+45 more)

### Community 237 - "Bit"
Cohesion: 0.05
Nodes (43): hamiltonian(), SimResult, simulate(), vqe(), VqeResult, Bit order, Chips and layouts from other tools, CLIQ for Python (+35 more)

### Community 238 - "Documentation Assessment"
Cohesion: 0.18
Nodes (12): paint(), Lines, after_noise(), At, Circuit, File, gate_named(), is_import() (+4 more)

### Community 239 - "Security Considerations"
Cohesion: 0.29
Nodes (6): Before starting, Checks before the user sees it, Making a CLIQ short, Publishing, only after the user's yes, Rendering, The shape

### Community 241 - "The estimated price in US dollars, or None when it is unknown."
Cohesion: 0.33
Nodes (10): apply(), apply_sub(), Block, controlled(), embed(), Gate, gates(), identity() (+2 more)

### Community 242 - "Ansatz"
Cohesion: 0.21
Nodes (14): angle_and_slope(), Ansatz, bfgs(), Compiled, minimise(), minimise_on(), minimise_with(), Noisy (+6 more)

### Community 243 - "A job submitted to a provider. ``id`` is ``provider:id`` as ``cliq run`` prints…"
Cohesion: 0.19
Nodes (16): backoff(), config(), config_quotes_everything_a_secret_or_body_can_hold(), curl_program(), curl_version(), curl_versions_are_read(), missing(), once() (+8 more)

### Community 244 - "Polls until the job completes. Raises :class:`HardwareError` if it failed, was…"
Cohesion: 0.25
Nodes (8): 12.1 A chip is a map of neighbours, 12.2 What a SWAP is, 12.3 Where you start matters, 12.4 When a SWAP goes wrong, 12.5 Big chips, and other tools, 12. Chips and SWAPs, Exercises, Summary

### Community 245 - "The counts of a finished job. A job submitted from this computer needs no…"
Cohesion: 0.22
Nodes (8): Briefs, Git, If something is missing, Leading the CLIQ team, Only the user, The feature path, The team, Who works on what

### Community 246 - "Asks the provider to cancel the job; returns the command's confirmation line."
Cohesion: 0.33
Nodes (6): run, test, shell, defaults, name, runs-on

### Community 247 - "tests/noise.rs"
Cohesion: 0.26
Nodes (14): a_noise_rate_is_a_probability(), a_seed_repeats_the_noise(), agrees(), circuit(), cliq(), damping_decays_by_the_chance_of_a_one_and_otherwise_leans_to_zero(), Dice, events() (+6 more)

### Community 248 - "A handle on a job by its id (``provider:id``), or ``"last"`` for the latest one…"
Cohesion: 0.33
Nodes (5): Before the first question, Round 1: 8 to 15 questions, Round 2, The feature interview, The spec

### Community 249 - "cmd_status"
Cohesion: 0.16
Nodes (16): stores(), lists(), go(), cmd_status(), gh_headers(), gh_tag(), datacite_versions(), http() (+8 more)

### Community 250 - "Team rules"
Cohesion: 0.33
Nodes (5): How to work here, Team rules, What members never do, Your part, Your report

### Community 251 - "stdio"
Cohesion: 0.29
Nodes (7): a_recompile_that_cannot_carry_swap_noise_ends_the_session(), a_recompile_that_no_longer_fits_the_chip_option_keeps_the_session(), a_wrong_chip_or_map_option_ends_the_run(), hardware_commands_at_the_prompt_start_where_the_prompt_shows(), recompiled(), session(), STAR

### Community 264 - "io.rs"
Cohesion: 0.16
Nodes (8): Cap, capturing(), eprint!, eprintln!, print!, println!, stderr_is_terminal(), stdin_is_terminal()

### Community 265 - "smoothScroll.ts"
Cohesion: 0.26
Nodes (11): go(), forget(), glideTo(), initSmoothScroll(), inOut(), jumpTo(), scrollTarget(), scrollToId() (+3 more)

### Community 266 - "vqe_with"
Cohesion: 0.24
Nodes (11): diagnose(), lines(), parse(), parse_as(), parse_failure(), parse_source(), plain(), vqe() (+3 more)

### Community 267 - "lines.rs"
Cohesion: 0.23
Nodes (8): a_mistake_is_reported_on_its_own_line(), a_step_shows_the_line_it_was_written_on(), an_openqasm_mistake_names_the_openqasm_line(), an_openqasm_step_shows_the_openqasm_line(), cliq(), COMMANDS, lines_of(), QASM

### Community 268 - "Blk"
Cohesion: 0.40
Nodes (5): Blk, For, If, While, With

### Community 269 - "Chipped"
Cohesion: 0.28
Nodes (3): Chipped, Site, Step

### Community 270 - "Program"
Cohesion: 0.22
Nodes (17): check(), cliq_to_mapped_qasm(), cliq_to_mapped_qasm_with(), cliq_to_qasm(), mapped_qasm(), mitigate(), narrow(), noise_report() (+9 more)

### Community 271 - "Kind"
Cohesion: 0.13
Nodes (14): Kind, Bit, Channel, Damp, Dep, Dep2, Fid, Idle (+6 more)

### Community 272 - "main.js"
Cohesion: 0.32
Nodes (6): call(), el(), results(), start(), vscode, waiting

### Community 273 - "classify"
Cohesion: 0.17
Nodes (16): classify(), Kind, Generic, One, Phase, Swap, Two, Native (+8 more)

### Community 274 - "13. A shaky computer: NOISE"
Cohesion: 0.13
Nodes (15): 13. A shaky computer: NOISE, A noise of your own: `KRAUS`, Exact noise instead of luck: `--density`, Keeping noise in a file, Noise for one gate or one qubit, Noise on large circuits, Noise that takes time: T1 and T2, Reading 0 and 1 wrong differently (+7 more)

### Community 276 - "noisy.rs"
Cohesion: 0.24
Nodes (5): Clock, misread_all(), PAULIS, Run, run()

### Community 277 - "Optimizer"
Cohesion: 0.20
Nodes (8): ALL, fmt_e(), java_exponent_format(), Optimizer, Bfgs, Cobyla, Lbfgs, Spsa

### Community 278 - "knob"
Cohesion: 0.67
Nodes (3): match, name, knob

### Community 279 - "bitstring"
Cohesion: 0.67
Nodes (3): match, name, bitstring

### Community 281 - "diagram.rs"
Cohesion: 0.06
Nodes (87): add_matrix(), apply(), base(), Change, checked_angle(), column(), count(), cut() (+79 more)

### Community 283 - "native.rs"
Cohesion: 0.03
Nodes (114): angle_result(), angle_tokens(), angle_with(), angles(), arith_atom(), arith_product(), arith_sum(), ascii_outside_comments() (+106 more)

### Community 284 - "Source"
Cohesion: 0.14
Nodes (14): Source, Bit, ChipGates, ChipReadout, ChipRelaxation, Damp, Dep, Dep2 (+6 more)

### Community 290 - "Shape"
Cohesion: 0.22
Nodes (9): Shape, File, Full, Grid, Ibm, Line, Links, Ring (+1 more)

### Community 293 - "The test round"
Cohesion: 0.25
Nodes (7): 1. What to try, 2. Build once, 3. Surfaces, 4. Compare, 5. Accounts and platforms, 6. Report, The test round

### Community 294 - "load"
Cohesion: 0.46
Nodes (5): load(), placed(), swaps_undone_on_one_way_out_of_a_block_leave_the_other_where_it_was(), t1_of(), the_rates_follow_a_qubit_through_swaps()

### Community 295 - "JobState"
Cohesion: 0.25
Nodes (7): JobState, Cancelled, Done, Failed, Queued, Running, Status

### Community 297 - "Outcomes"
Cohesion: 0.15
Nodes (12): break_and_continue_run(), Damped, Decayed, Leaned, Nothing, exec_plain(), final_probs(), measure_collapses() (+4 more)

### Community 298 - "par.rs"
Cohesion: 0.39
Nodes (5): configured(), map(), pool(), split(), threads()

### Community 299 - "cliq"
Cohesion: 0.43
Nodes (5): cliq(), Dir, the_command_and_the_prompt_mitigate(), the_vqe_command_takes_a_noise_file_and_mitigation(), vqe_refuses_shots_on_the_command_line()

### Community 300 - "CLIQ handover: media, marketing and videos (28 December 2026)"
Cohesion: 0.29
Nodes (6): CLIQ handover: media, marketing and videos (28 December 2026), LinkedIn, Preferences, Project, Still open, YouTube Shorts

### Community 301 - "Install.tsx"
Cohesion: 0.38
Nodes (5): detect(), Install(), send(), Tab, tabs

### Community 302 - "Critical Issues (Must Fix Immediately)"
Cohesion: 0.40
Nodes (5): 1. Hardcoded Database Credentials in Configuration, 2. Overly Permissive CORS Configuration, 3. System.out/System.err Redirection Without Thread Safety, 4. Arbitrary Code Execution via Web API, Critical Issues (Must Fix Immediately)

### Community 303 - "playwright-firefox"
Cohesion: 0.50
Nodes (3): npx, playwright-firefox, @playwright/mcp

### Community 304 - "Backend"
Cohesion: 0.33
Nodes (6): Backend, Density, Mps, Stabilizer, StateVector, JsonRequest

## Knowledge Gaps
- **144 isolated node(s):** `npx`, `@playwright/mcp`, `Line`, `Ring`, `Star` (+139 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2054 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **49 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `items` connect `Critical Issues (Must Fix Immediately)` to `contributes`?**
  _High betweenness centrality (0.165) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `C` (e.g. with `combine()` and `outcomes()`) actually correct?**
  _`C` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `npx`, `@playwright/mcp`, `Line` to the rest of the system?**
  _144 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `hardware.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08114035087719298 - nodes in this community are weakly interconnected._
- **Why does `cliq.run.extraArgs` connect `contributes` to `Critical Issues (Must Fix Immediately)`?**
  _High betweenness centrality (0.165) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `parse_circuit()` (e.g. with `vqe_with()` and `feedback_blocks_run_on_both_backends()`) actually correct?**
  _`parse_circuit()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **Should `docs.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1027450980392157 - nodes in this community are weakly interconnected._