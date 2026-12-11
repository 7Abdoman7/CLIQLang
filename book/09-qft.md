# 9. The quantum Fourier transform

[Contents](README.md) · Previous: [8. Grover's search](08-grover.md) · Next: [10. Noise and error correction](10-noise.md)

The **quantum Fourier transform** (QFT) is the engine of Shor's factoring algorithm and of
**phase estimation**, which in turn powers much of quantum chemistry. It turns a number into a
pattern of phases, and a pattern of phases back into a number.

## 9.1 What the QFT does

On `n` qubits (`N = 2ⁿ` basis states), the QFT sends each basis state `|x⟩` to an even
superposition whose phases turn at a speed set by `x`:

```text
QFT |x⟩ = (1/√N) · Σₖ e^(2πi·x·k/N) |k⟩
```

For `x = 0` all phases are 0, so `QFT|0...0⟩` is the even superposition (just like `H`s). For
`x = 1` the phase goes once around the circle as `k` counts up; for `x = 2`, twice; and so on.
With one qubit, the QFT **is** `H`.

## 9.2 The circuit

The QFT has a neat product form. Working from the top (qubit 0 is the high bit):

1. `H` on qubit 0, then a **controlled phase** onto qubit 0 from each qubit below it:
   `P(pi/2)` from qubit 1, `P(pi/4)` from qubit 2, `P(pi/8)` from qubit 3, ...
2. The same for qubit 1 with the qubits below it, and so on down to the last qubit, which only
   gets an `H`.
3. Reverse the order of the qubits with SWAPs.

A controlled phase is written `P(angle) [control] [target]`. It multiplies `|11⟩` by the phase
and nothing else, so it is symmetric: control and target can be swapped.

Here is a QFT on 2 qubits applied to `|01⟩` (x = 1):

[`examples/09-qft/qft2-of-1.cliq`](examples/09-qft/qft2-of-1.cliq):

```cliq
# QFT on 2 qubits, applied to |01> (x = 1)
X [1]
H [0]
P(pi/2) [1] [0]
H [1]
SWAP [] [0,1]
```

```text
$ cliq qft2-of-1.cliq
cliq> frun
Time elapsed: 0.005 ms (0.000 s)

cliq> state
Current step: 6/5
At end of circuit.
State Vector:
  |00⟩ : 0.5000 (P = 0.250000)
  |01⟩ : 0.5000i (P = 0.250000)
  |10⟩ : -0.5000 (P = 0.250000)
  |11⟩ : -0.5000i (P = 0.250000)

cliq> exit
Exiting.
```

The amplitudes are `0.5`, `0.5i`, `−0.5`, `−0.5i`: a phase that turns a quarter turn per step,
once around the circle. That is `e^(2πi·1·k/4)`.

Exercises 9.1 and 9.2 ask you to build the QFT on 2 and 3 qubits. The checker runs your circuit
on every input and compares it with the QFT matrix.

## 9.3 Phase estimation

Suppose a gate `U` leaves a state `|u⟩` unchanged except for a phase: `U|u⟩ = e^(2πi·φ)|u⟩`.
**Phase estimation** measures `φ`. Here `U` is `P(PHI)` and `|u⟩` is `|1⟩`, so `φ = PHI/2π`.

1. Put the eigenstate `|1⟩` on the target qubit and `H` on every counting qubit.
2. Counting qubit `j` controls `U` applied `2ʲ` times, where `j` counts from the **low** bit:
   the last counting qubit controls `P(PHI)`, the one above it `P(2*PHI)`, the one above that
   `P(4*PHI)`. Each controlled `U` kicks its phase back onto the counting qubit (section 7.2).
3. The counting qubits now hold exactly the phase pattern `QFT|k⟩` makes, for `φ = k/N`. So run
   the **inverse QFT** and measure `k`.

The inverse QFT is the QFT backwards: the gates in reverse order, every phase negated (`P(-pi/2)`
instead of `P(pi/2)`), and `H` and `SWAP` stay as they are.

In exercise 9.3 the line `DEFINE PHI = 2*pi*3/8` sets the phase. The checker swaps in several
values `2*pi*k/8` and expects your counting qubits to read `k` in binary.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 9.1 | [`9.1-qft-2.cliq`](exercises/09-qft/9.1-qft-2.cliq) | The QFT on 2 qubits. |
| 9.2 | [`9.2-qft-3.cliq`](exercises/09-qft/9.2-qft-3.cliq) | The QFT on 3 qubits. |
| 9.3 | [`9.3-phase-estimation.cliq`](exercises/09-qft/9.3-phase-estimation.cliq) | Read a hidden phase in binary. |

## Summary

* `QFT|x⟩` is an even superposition with phases turning `x` times around the circle.
* Circuit: `H` and controlled phases `P(pi/2)`, `P(pi/4)`, ... on each qubit, then reverse the
  qubits.
* Phase estimation: controlled powers of `U` kick the phase onto counting qubits, and an
  inverse QFT reads it out as a binary number.
