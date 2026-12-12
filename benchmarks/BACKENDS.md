# Benchmarks: stabilizer and MPS backends

`benchmarks/backends.py`, 2026-12-12, x86_64, 20 logical CPUs (one thread used), median of 3.
CLIQ times are whole processes (start, circuit read, run, JSON); Aer times are `run()` only (see the script header).

## GHZ states

| qubits | CLIQ stabilizer (1000 shots) | Aer stabilizer (1000 shots, run only) | CLIQ MPS (1000 shots) |
|---|---|---|---|
| 100 | 7 ms | 137 ms | 7 ms |
| 1000 | 38 ms | 73.1 s | 54 ms |
| 2000 | 179 ms | n/a | n/a |
| 5000 | 2214 ms | n/a | n/a |

## Random Clifford circuits (H S Sdg X Y Z layers, then CX/CZ on random pairs)

| qubits x layers | gates | CLIQ stabilizer (100 shots) | Aer stabilizer (100 shots, run only) |
|---|---|---|---|
| 100 x 20 | 3000 | 16 ms | 37 ms |
| 500 x 20 | 15000 | 120 ms | 1044 ms |
| 1000 x 20 | 30000 | 380 ms | n/a |

## Low-entanglement circuits (12 brickwork layers of Ry, Rz, CX, bond limit 16: the exact state needs bond 64)

| qubits | CLIQ MPS bond<=16 (100 shots) | max bond | truncation error | Aer MPS bond<=16 (100 shots, run only) |
|---|---|---|---|---|
| 24 | 48 ms | 16 | 6.29e-02 | 27 ms |
| 30 | 69 ms | 16 | 3.24e-02 | 35 ms |
| 50 | 125 ms | 16 | 7.77e-02 | 66 ms |
| 100 | 277 ms | 16 | 2.19e-01 | 131 ms |

## For scale: the state vector at its 24-qubit limit

| qubits | CLIQ state vector `frun` (circuit above) | CLIQ MPS bond<=16 | CLIQ MPS exact (bond<=1024) |
|---|---|---|---|
| 20 | 46 ms | 3 ms | 2 ms |
| 24 | 982 ms | 3 ms | 3 ms |

Notes: Aer's stabilizer method takes 73 s for a 1000-qubit GHZ state with 1000 shots (it measures every shot on its own); CLIQ draws all shots from one reference sample. Aer's MPS `run()` is faster than CLIQ's whole process on the low-entanglement circuits (CLIQ's SVD is a plain Jacobi, and its time includes process start); Aer's compiled code wins there and CLIQ does not claim otherwise. `n/a` rows were not run. The stabilizer rows of the 1000 x 20 random circuit have no Aer number because the run was skipped for size.
