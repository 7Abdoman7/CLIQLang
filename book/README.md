# Learn quantum circuits with CLIQ

A hands-on course that takes you from a single qubit to the variational quantum eigensolver
(VQE). Every chapter explains one idea with small circuits you can run, then hands you
exercises: **you** write the circuit, and `cliq check` tells you whether it works and, if not,
what is off.

You need no physics beyond high-school algebra, and no programming beyond typing a text file.
For the CLIQ language itself (every gate, loop and command), see the
[Walkthrough](../docs/WALKTHROUGH.md); this book links to the parts it uses.

You can also take the whole course in your browser, with nothing to install, at
[cliqlang.org](https://cliqlang.org/#/learn). There you can type a circuit, or press
**Build by clicking** above any editor to pick gates and drag them onto the wires; the text is
written for you.

## Getting started

1. Install CLIQ (see the [main README](../README.md#install)). Check that `cliq check --list`
   prints the list of exercises.
2. Get the book's files: clone the repository, or download the `book/` folder.
3. Work in [`exercises/`](exercises/). Each `.cliq` file there is a starter: the comments at
   the top say what to build, and the first line names the exercise (`# exercise: 2.1`).

## How to do an exercise

```text
$ cd book/exercises/02-superposition
$ cliq 2.1-plus.cliq              # step through your circuit (run, f, b, state, draw)
$ cliq check 2.1-plus.cliq        # grade it
Exercise 2.1: A fair coin |+>
✓ Passed
```

When it does not pass yet, `cliq check` shows what it expected, what your circuit made, and a
first hint. `cliq check <file> --hint 2` shows the next hint. Worked solutions are in
[`solutions/`](solutions/); try before you look.

Some exercises test your circuit on more than one input. The checker may prepare a starting
state before your circuit runs, run your circuit on every basis state, or swap in its own
oracle or error on the line marked `# <- cliq check swaps this line`. Keep that marker in your
file. A circuit that measures is run 200 times, so it must work for every measurement outcome.

Editing in VS Code? The [CLIQ extension](../editors/vscode/README.md) highlights `.cliq` files,
underlines mistakes, runs the file with a click and has a **CLIQ: Check Exercise** command.

## Contents

| Chapter | You learn | Exercises |
|---|---|---|
| [1. Qubits and the X gate](01-qubits.md) | kets, registers, your first gates | 1.1 to 1.3 |
| [2. Superposition](02-superposition.md) | amplitudes, `H`, interference | 2.1 to 2.4 |
| [3. Phase and rotations](03-phase.md) | phases, the Bloch sphere, `Rx`/`Ry`/`Rz` | 3.1 to 3.4 |
| [4. Measurement](04-measurement.md) | the Born rule, collapse, `if`, other bases | 4.1 to 4.3 |
| [5. Entanglement](05-entanglement.md) | CNOT, Bell pairs, GHZ, SWAP | 5.1 to 5.5 |
| [6. Teleportation and superdense coding](06-teleportation.md) | no-cloning, two protocols | 6.1, 6.2 |
| [7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani](07-oracles.md) | oracles, phase kickback | 7.1, 7.2 |
| [8. Grover's search](08-grover.md) | amplitude amplification, the diffuser | 8.1, 8.2 |
| [9. The quantum Fourier transform](09-qft.md) | the QFT, phase estimation | 9.1 to 9.3 |
| [10. Noise and error correction](10-noise.md) | noise models, bit- and phase-flip codes | 10.1, 10.2 |
| [11. VQE: finding the lowest energy](11-vqe.md) | Hamiltonians, ansatz circuits, H₂ | 11.1 to 11.3 |
| [12. Chips and SWAPs](12-chips.md) | chip shapes, `MAP`, routing SWAPs | 12.1 to 12.4 |

The examples shown in each chapter are in [`examples/`](examples/), and all the output in the
book is what CLIQ really prints (measurements are random, so yours may differ).

The book is free, and `cliq check` does not grade generosity. If it taught you something, you can
[support me on PayPal](https://paypal.me/Abdoman77). It will be converted into coffee, and the
coffee into more exercises.

## Conventions

* Qubits are numbered from 0, and CLIQ writes a register with **qubit 0 first**: `|100⟩` means
  qubit 0 is 1 and the others are 0. (Qiskit writes qubit 0 last.)
* Angles are in radians: `pi` is half a turn.
* `√2` is written `sqrt2` in the exercise comments, and `⟩` as `>`.
