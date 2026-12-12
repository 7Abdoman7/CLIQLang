> **Historical: raw output of the `rust-anything` analysis of the Java code that began the Rust port. The port is finished and the Java code is retired.**

# Rust migration plan: my-maven-project (Java)

1 package, 115 source files (22542 lines), 43 test files, 0 UI files, grouped into 13 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 5 | 7 | 1 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/main/java/CLIQ/VQE/Validation/` | 174 | 73 | 87 | 1 | JNI | Regex features the `regex` crate lacks (4); String offsets and slicing (1); Null references (2) |
| 2 | `scratch/` | 323 | 63 | 69 | 0 | JNI | String offsets and slicing (1); Dynamic typing (5); Integer width and overflow (4) |
| 3 | `src/main/java/CLIQ/VQE/Hamiltonian/` | 477 | 51 | 35 | 3 | JNI | Regex features the `regex` crate lacks (11); Regexes built at runtime (2); String offsets and slicing (1) |
| 4 | `src/main/java/Engine/` | 8142 | 28 | 0 | 8 | JNI | String offsets and slicing (134); Hash iteration order (16); Regex features the `regex` crate lacks (5) |
| 5 | `src/main/java/CLIQ/CLI/` | 9339 | 28 | 0 | 5 | JNI | Regex features the `regex` crate lacks (176); Regexes built at runtime (156); String offsets and slicing (141) |
| 6 | `src/main/java/CLIQ/VQE/Core/` | 1172 | 25 | 2 | 16 | JNI | String offsets and slicing (16); Hash iteration order (9); Regex features the `regex` crate lacks (2) |
| 7 | `src/main/java/CLIQ/VQE/Utils/` | 1295 | 20 | 0 | 0 | JNI | Regexes built at runtime (30); Regex features the `regex` crate lacks (15); String offsets and slicing (11) |

### `src/main/java/CLIQ/VQE/Validation/`

174 lines in 1 file, wave 0, priority 73, readiness 87, bridge **JNI**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- Regex features the `regex` crate lacks x4: `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:5`, `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:14`, `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:15`
- String offsets and slicing x1: `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:120`
- Null references x2: `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:73`, `src/main/java/CLIQ/VQE/Validation/VQEValidator.java:181`

### `scratch/`

323 lines in 4 files, wave 2, priority 63, readiness 69, bridge **JNI**.

- Imports `src/main/java/CLIQ/CLI/`, `src/main/java/CLIQ/VQE/Calculation/`, `src/main/java/CLIQ/VQE/Core/`, `src/main/java/CLIQ/VQE/Hamiltonian/`, `src/main/java/Engine/`: port them first, or port them together.
- String offsets and slicing x1: `scratch/VQECircuitDebug.java:40`
- Dynamic typing x5: `scratch/EigenvalueCheck.java:107`, `scratch/MatrixDebug.java:14`, `scratch/MatrixDebug.java:22`
- Integer width and overflow x4: `scratch/EigenvalueCheck.java:82`, `scratch/EigenvalueCheck.java:132`, `scratch/VQECircuitDebug.java:91`
- Division and modulo x4: `scratch/EigenvalueCheck.java:82`, `scratch/EigenvalueCheck.java:131`, `scratch/MatrixDebug2.java:86`
- Null references x4: `scratch/MatrixDebug.java:44`, `scratch/MatrixDebug.java:62`, `scratch/MatrixDebug2.java:36`
- Exceptions x18: `scratch/EigenvalueCheck.java:27`, `scratch/EigenvalueCheck.java:46`, `scratch/MatrixDebug.java:13`

### `src/main/java/CLIQ/VQE/Hamiltonian/`

477 lines in 4 files, wave 1, priority 51, readiness 35, bridge **JNI**.

- Import cycle with src/main/java/CLIQ/VQE/Optimization/, src/main/java/CLIQ/VQE/Debugging/, src/main/java/CLIQ/VQE/Calculation/, src/main/java/CLIQ/VQE/Utils/, src/main/java/Engine/matrix/, src/main/java/Engine/, src/main/java/CLIQ/VQE/Analysis/, src/main/java/CLIQ/VQE/Core/, src/main/java/CLIQ/CLI/: port them together.
- Imports `src/main/java/Engine/`: port it first, or port them together.
- 3 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- Regex features the `regex` crate lacks x11: `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:5`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:6`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:16`
- Regexes built at runtime x2: `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:76`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:138`
- String offsets and slicing x1: `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:70`
- Hash iteration order x1: `src/main/java/CLIQ/VQE/Hamiltonian/QubitCalculator.java:83`
- Integer width and overflow x9: `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:34`, `src/main/java/CLIQ/VQE/Hamiltonian/PauliOperator.java:113`, `src/main/java/CLIQ/VQE/Hamiltonian/PauliOperator.java:235`
- Callback-shaped APIs x7: `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:78`, `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:92`, `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:101`
- Dynamic typing x4: `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:91`, `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:100`, `src/main/java/CLIQ/VQE/Hamiltonian/Hamiltonian.java:109`
- Null references x4: `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:30`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:170`, `src/main/java/CLIQ/VQE/Hamiltonian/QubitCalculator.java:21`
- Exceptions x29: `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:31`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:44`, `src/main/java/CLIQ/VQE/Hamiltonian/HamiltonianParser.java:47`

### `src/main/java/Engine/`

8142 lines in 66 files, wave 1, priority 28, readiness 0, bridge **JNI**.

- Import cycle with src/main/java/CLIQ/VQE/Optimization/, src/main/java/CLIQ/VQE/Debugging/, src/main/java/CLIQ/VQE/Calculation/, src/main/java/CLIQ/VQE/Utils/, src/main/java/Engine/matrix/, src/main/java/CLIQ/VQE/Hamiltonian/, src/main/java/CLIQ/VQE/Analysis/, src/main/java/CLIQ/VQE/Core/, src/main/java/CLIQ/CLI/: port them together.
- Imports `src/main/java/CLIQ/CLI/`, `src/main/java/Engine/matrix/`: port them first, or port them together.
- 8 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- String offsets and slicing x134: `src/main/java/Engine/Complex.java:537`, `src/main/java/Engine/Complex.java:538`, `src/main/java/Engine/Complex.java:546`
- Hash iteration order x16: `src/main/java/Engine/GateProperty.java:27`, `src/main/java/Engine/GateProperty.java:36`, `src/main/java/Engine/Mathlib.java:76`
- Regex features the `regex` crate lacks x5: `src/main/java/Engine/MatrixExpressionEvaluator.java:4`, `src/main/java/Engine/MatrixExpressionEvaluator.java:5`, `src/main/java/Engine/MatrixExpressionEvaluator.java:50`
- Dynamic typing x453: `src/main/java/Engine/BLASBenchmark.java:77`, `src/main/java/Engine/BLASBenchmark.java:168`, `src/main/java/Engine/BLASBenchmark.java:222`
- Null references x333: `src/main/java/Engine/BLASBenchmark.java:55`, `src/main/java/Engine/BLASBenchmark.java:70`, `src/main/java/Engine/BLASBenchmark.java:136`
- Integer width and overflow x330: `src/main/java/Engine/BLASBenchmark.java:251`, `src/main/java/Engine/BLASBenchmark.java:253`, `src/main/java/Engine/BLASBenchmark.java:313`
- Division and modulo x158: `src/main/java/Engine/BLASBenchmark.java:77`, `src/main/java/Engine/BLASBenchmark.java:80`, `src/main/java/Engine/BLASBenchmark.java:168`
- Class inheritance x45: `src/main/java/Engine/Argument.java:14`, `src/main/java/Engine/Assignment.java:11`, `src/main/java/Engine/BinaryOp.java:6`
- Global and app state x36: `src/main/java/Engine/BLASOptimizer.java:19`, `src/main/java/Engine/BLASOptimizer.java:20`, `src/main/java/Engine/BLASOptimizer.java:21`
- Concurrency x12: `src/main/java/Engine/ExpressionParser.java:76`, `src/main/java/Engine/ExpressionParser.java:85`, `src/main/java/Engine/ExpressionParser.java:98`
- Callback-shaped APIs x11: `src/main/java/Engine/ConditionalOp.java:38`, `src/main/java/Engine/ConditionalOp.java:41`, `src/main/java/Engine/ConditionalOp.java:44`
- Reflection and prototypes x4: `src/main/java/Engine/BLASOptimizer.java:103`, `src/main/java/Engine/ExponentialFunction.java:60`, `src/main/java/Engine/Norm.java:57`
- State outside the arguments (globals, environment) x3: `src/main/java/Engine/BLASOptimizer.java:15`, `src/main/java/Engine/BLASOptimizer.java:16`, `src/main/java/Engine/QuantumState.java:44`
- Exceptions x224: `src/main/java/Engine/BLASBenchmark.java:40`, `src/main/java/Engine/BLASBenchmark.java:59`, `src/main/java/Engine/BLASBenchmark.java:63`
- Clock and random numbers x73: `src/main/java/Engine/BLASBenchmark.java:21`, `src/main/java/Engine/BLASBenchmark.java:49`, `src/main/java/Engine/BLASBenchmark.java:51`

### `src/main/java/CLIQ/CLI/`

9339 lines in 19 files, wave 1, priority 28, readiness 0, bridge **JNI**.

- 1 Maven dependency not in the crate table: check it by hand.
- Import cycle with src/main/java/CLIQ/VQE/Optimization/, src/main/java/CLIQ/VQE/Debugging/, src/main/java/CLIQ/VQE/Calculation/, src/main/java/CLIQ/VQE/Utils/, src/main/java/Engine/matrix/, src/main/java/Engine/, src/main/java/CLIQ/VQE/Hamiltonian/, src/main/java/CLIQ/VQE/Analysis/, src/main/java/CLIQ/VQE/Core/: port them together.
- Imports `src/main/java/CLIQ/VQE/Core/`, `src/main/java/CLIQ/VQE/Hamiltonian/`, `src/main/java/CLIQ/VQE/Utils/`, `src/main/java/Engine/`: port them first, or port them together.
- 5 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- Regex features the `regex` crate lacks x176: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:5`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:278`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:291`
- Regexes built at runtime x156: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:411`, `src/main/java/CLIQ/CLI/AdvancedOptimizationPasses.java:165`, `src/main/java/CLIQ/CLI/AdvancedOptimizationPasses.java:522`
- String offsets and slicing x141: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:465`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:473`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:509`
- Hash iteration order x87: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:28`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:29`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:30`
- Null references x147: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:69`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:75`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:108`
- Dynamic typing x129: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:429`, `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:380`, `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:381`
- Division and modulo x49: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:531`, `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:451`, `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:452`
- Callback-shaped APIs x36: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:40`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:41`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:71`
- Integer width and overflow x34: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:522`, `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:448`, `src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java:383`
- Class inheritance x11: `src/main/java/CLIQ/CLI/AdvancedOptimizationPasses.java:113`, `src/main/java/CLIQ/CLI/AdvancedOptimizationPasses.java:229`, `src/main/java/CLIQ/CLI/AdvancedOptimizationPasses.java:327`
- Reflection and prototypes x6: `src/main/java/CLIQ/CLI/AdvancedExpressionEvaluator.java:506`, `src/main/java/CLIQ/CLI/WhileOperation.java:338`, `src/main/java/CLIQ/CLI/WhileOperation.java:340`
- State outside the arguments (globals, environment) x2: `src/main/java/CLIQ/CLI/CliqExecutor.java:1467`, `src/main/java/CLIQ/CLI/ColorUtils.java:118`
- Exceptions x308: `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:334`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:347`, `src/main/java/CLIQ/CLI/AdvancedDependencyResolver.java:372`
- Clock and random numbers x19: `src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java:187`, `src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java:296`, `src/main/java/CLIQ/CLI/AdvancedFileOutputSystem.java:433`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. CLIQ (`.`, portable, 43 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/main/java/CLIQ/VQE/Validation/` | ready | 174 | 87 | JNI | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 1 | `src/main/java/CLIQ/VQE/Debugging/` | ready | 183 | 78 | JNI | Dynamic typing (6); Division and modulo (4) |
| 1 | `src/main/java/CLIQ/VQE/Optimization/` | ready | 282 | 73 | JNI | Integer width and overflow (10); Division and modulo (9) |
| 1 | `src/main/java/CLIQ/VQE/Calculation/` | ready | 209 | 71 | JNI | Regex features the `regex` crate lacks (6); String offsets and slicing (1) |
| 1 | `src/main/java/CLIQ/VQE/Analysis/` | caution | 320 | 65 | JNI | Integer width and overflow (8); Division and modulo (8) |
| 1 | `src/main/java/Engine/matrix/` | caution | 518 | 37 | JNI | String offsets and slicing (12); Regex features the `regex` crate lacks (2) |
| 1 | `src/main/java/CLIQ/VQE/Hamiltonian/` | caution | 477 | 35 | JNI | Regex features the `regex` crate lacks (11); Regexes built at runtime (2) |
| 1 | `src/main/java/CLIQ/VQE/Core/` | caution | 1172 | 2 | JNI | String offsets and slicing (16); Hash iteration order (9) |
| 1 | `src/main/java/CLIQ/CLI/` | caution | 9339 | 0 | JNI | Regex features the `regex` crate lacks (176); Regexes built at runtime (156) |
| 1 | `src/main/java/CLIQ/VQE/Utils/` | caution | 1295 | 0 | JNI | Regexes built at runtime (30); Regex features the `regex` crate lacks (15) |
| 1 | `src/main/java/Engine/` | caution | 8142 | 0 | JNI | String offsets and slicing (134); Hash iteration order (16) |
| 2 | `scratch/` | ready | 323 | 69 | JNI | String offsets and slicing (1); Dynamic typing (5) |
| 2 | `src/main/java/CLIQ/web/` | blocked | 108 | 66 | JNI | Hash iteration order (3); Null references (6) |

## Maven dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `org.springframework` | 1 | axum | none | a framework is an application rewrite, not a port |
| `CLIQ.VQE` | 1 | ? | unknown |  |
| `org.jline` | 1 | ? | unknown |  |
| `com.google.gson` | 1 | serde_json | good |  |

## Blocked

- `src/main/java/CLIQ/web/`: `org.springframework` has no Rust equivalent.

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Python `//` and `%` floor toward negative infinity (the remainder takes the sign of the divisor); Rust `/` and `%` truncate. `div_euclid` and `rem_euclid` equal the floor forms only for a positive divisor (`7.div_euclid(-2)` is -3, Python's `7 // -2` is -4): write `q = a / b; if a % b != 0 && (a < 0) != (b < 0) { q - 1 }` and `r = a % b; if r != 0 && (r < 0) != (b < 0) { r + b }`, and record negative divisors. C division by zero is undefined.
- **Hash iteration order** (High): Set and map iteration order comes from the source language's hash function. A port cannot reproduce it: sort before output, or make the order part of the contract.
- **Concurrency** (Medium): Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a line-by-line translation; keep concurrency in the caller where possible.
- **Null references** (Medium): Any reference may be null in the source: decide per parameter whether it is `Option` and what null means, instead of mapping every value to `Option`.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.
- **Global and app state** (Medium): The result depends on state the running app owns: a singleton reached through a static accessor (`LocaleManager.instance()`, `getInstance()`) or a static field that changes. A port has no such state to read, so `bridge` keeps a function that reads it, directly or through the unit's other functions, in the original. Port the pure part with that state as parameters (the locale, the visitor id) and leave the read in the caller.
