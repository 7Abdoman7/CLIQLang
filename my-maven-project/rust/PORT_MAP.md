# Port map: my-maven-project

1 of 13 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original | Last change |
| --- | --- | --- | --- | ---: | ---: | --- | --- |
| `src/main/java/CLIQ/VQE/Validation/` | `rust/validation-rs` (deleted 2026-12-10, ADR-054) | `makeVQECompatible`, `isVQECompatibleGate` | `validateForVQE`, `suggestFixes`, `main` | 424 | 424/424 | unchanged | none |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| `scratch/` | ready | 323 | 4 | 69 |
| `src/main/java/CLIQ/VQE/Hamiltonian/` | caution | 477 | 8 | 35 |
| `src/main/java/Engine/` | caution | 8142 | 121 | 0 |
| `src/main/java/CLIQ/CLI/` | caution | 9339 | 34 | 0 |
| `src/main/java/CLIQ/VQE/Core/` | caution | 1172 | 12 | 2 |
| `src/main/java/CLIQ/VQE/Utils/` | caution | 1295 | 10 | 0 |
| `src/main/java/CLIQ/VQE/Calculation/` | ready | 209 | 0 | 71 |
| `src/main/java/CLIQ/VQE/Debugging/` | ready | 183 | 0 | 78 |
| `src/main/java/CLIQ/VQE/Analysis/` | caution | 320 | 4 | 65 |
| `src/main/java/CLIQ/VQE/Optimization/` | ready | 282 | 0 | 73 |
| `src/main/java/Engine/matrix/` | caution | 518 | 9 | 37 |
| `src/main/java/CLIQ/web/` | blocked | 108 | 1 | 66 |

1 of these unit has no port on purpose (1 blocked, 0 kept in the original), so 11 units are left to port:

- `src/main/java/CLIQ/web/`: blocked, `org.springframework` has no Rust equivalent

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
