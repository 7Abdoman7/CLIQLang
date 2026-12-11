# 2. Superposition

[Contents](README.md) · Previous: [1. Qubits](01-qubits.md) · Next: [3. Phase and rotations](03-phase.md)

This is where qubits stop looking like bits. A qubit can be in a **superposition**: partly
`|0⟩` and partly `|1⟩` at the same time.

## 2.1 Amplitudes

The state of one qubit is a pair of numbers, one for `|0⟩` and one for `|1⟩`:

```text
a|0⟩ + b|1⟩
```

`a` and `b` are called **amplitudes**. When you look at (measure) the qubit, you see `0` with
probability `a²` and `1` with probability `b²`. Since you always see something, the
probabilities add up to one: `a² + b² = 1`.

(Amplitudes can also be negative, or even complex numbers. Then the probability is the
*squared size* `|a|²`. Chapter 3 is about that.)

`|0⟩` is the case `a = 1, b = 0`, and `|1⟩` is `a = 0, b = 1`. Everything in between is new.

## 2.2 The Hadamard gate

The gate that makes superpositions is the **Hadamard** gate, `H`:

* `H|0⟩ = (|0⟩ + |1⟩)/√2`, called `|+⟩` ("plus"),
* `H|1⟩ = (|0⟩ − |1⟩)/√2`, called `|−⟩` ("minus").

`1/√2 ≈ 0.7071`, and `0.7071² = 0.5`: both states give `0` or `1` with equal chance, like a
fair coin.

[`examples/02-superposition/coin.cliq`](examples/02-superposition/coin.cliq):

```cliq
# A quantum coin
H [0]
```

```text
$ cliq coin.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/1: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

You can flip this coin many times with `run <shots>`. CLIQ runs the circuit that many times,
reads the qubit at the end of each run, and counts what it saw:

```text
$ cliq coin.cliq
cliq> run 1000
Shots: 1000
Qubits: 1
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  1         510      0.510000
  0         490      0.490000

cliq> exit
Exiting.
```

## 2.3 Interference: H twice

Here is the first truly quantum thing in this book. Apply `H` **twice**:

[`examples/02-superposition/h-twice.cliq`](examples/02-superposition/h-twice.cliq):

```cliq
# A coin flip, then another one
H [0]
H [0]
```

If `H` were just a coin flip, two flips would still be a fair coin. But:

```text
$ cliq h-twice.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/2: L3: H C[] T[0]
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |0⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

The qubit is back to `|0⟩`, every time. What happened? The second `H` sends the `|0⟩` part to
`(|0⟩ + |1⟩)/√2` and the `|1⟩` part to `(|0⟩ − |1⟩)/√2`. Adding them up, the two `|0⟩`
pieces have the same sign and add, while the two `|1⟩` pieces have opposite signs and cancel:

```text
H (|0⟩ + |1⟩)/√2 = ½(|0⟩ + |1⟩) + ½(|0⟩ − |1⟩) = |0⟩
```

This canceling is called **interference**. Amplitudes can cancel each other; probabilities
cannot. Every quantum algorithm in this book works by arranging for the wrong answers to cancel
and the right answers to add up.

Now try `X` then `H` and `H` again: you get `|−⟩` in the middle and `|1⟩` at the end. The minus
sign in `|−⟩` is invisible to a single measurement (it is still a fair coin), but it changes
what the next gate does.

## 2.4 Many qubits in superposition

With `n` qubits there are `2ⁿ` basis states (`|000⟩`, `|001⟩`, ..., `|111⟩` for three), and
the state has one amplitude for each. An `H` on each qubit spreads the state evenly over all of
them:

[`examples/02-superposition/uniform-2.cliq`](examples/02-superposition/uniform-2.cliq):

```cliq
# Two coins at once: four results, each with chance 1/4
H [0,1]
```

```text
$ cliq uniform-2.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/1: L2: H C[] T[0,1]
New State Vector:
  |00⟩ : 0.5000 (P = 0.250000)
  |01⟩ : 0.5000 (P = 0.250000)
  |10⟩ : 0.5000 (P = 0.250000)
  |11⟩ : 0.5000 (P = 0.250000)
Final State Vector:
  |00⟩ : 0.5000 (P = 0.250000)
  |01⟩ : 0.5000 (P = 0.250000)
  |10⟩ : 0.5000 (P = 0.250000)
  |11⟩ : 0.5000 (P = 0.250000)

cliq> exit
Exiting.
```

Each of the four amplitudes is `1/2`, and `(1/2)² = 1/4`. With 3 qubits you get 8 amplitudes of
`1/√8`, with 20 qubits about a million. This is the famous "exponential" size of the quantum
state. (It is also why simulating a quantum computer on a normal one gets hard quickly: CLIQ
keeps every amplitude in memory, up to 24 qubits.)

Superposition alone does not make a quantum computer powerful. Measuring this state just gives
a random number. The power comes from interference: steering the amplitudes so that useful
answers come out.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 2.1 | [`2.1-plus.cliq`](exercises/02-superposition/2.1-plus.cliq) | Make `\|+⟩`. |
| 2.2 | [`2.2-minus.cliq`](exercises/02-superposition/2.2-minus.cliq) | Make `\|−⟩`. |
| 2.3 | [`2.3-uniform.cliq`](exercises/02-superposition/2.3-uniform.cliq) | An equal superposition of all 8 three-qubit numbers. |
| 2.4 | [`2.4-three-qubits.cliq`](exercises/02-superposition/2.4-three-qubits.cliq) | Qubit 0 `\|+⟩`, qubit 1 `\|1⟩`, qubit 2 `\|−⟩`, all at once. |

Tip for 2.4: write down what each qubit needs on its own, then put the gates in one file. CLIQ
shows the combined state, where signs multiply: a `−` on qubit 2 shows up in every basis state
whose last digit is 1.

## Summary

* A qubit's state is `a|0⟩ + b|1⟩`; you see `0` with probability `|a|²` and `1` with `|b|²`.
* `H` makes `|+⟩` from `|0⟩` and `|−⟩` from `|1⟩`, and undoes itself.
* Amplitudes can cancel (interference). That is the engine of every quantum algorithm.
* `n` qubits have `2ⁿ` amplitudes. `run <shots>` shows how often each result comes up.
