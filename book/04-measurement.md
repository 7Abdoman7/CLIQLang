# 4. Measurement

[Contents](README.md) · Previous: [3. Phase and rotations](03-phase.md) · Next: [5. Entanglement](05-entanglement.md)

So far you have looked at the state with `state` and `run`. A real quantum computer cannot do
that: the only way to learn anything about the qubits is to **measure** them, and measuring
changes them. This chapter is about what measurement does and how a circuit can act on what it
saw.

## 4.1 The rules of measurement

When you measure a qubit in the state `a|0⟩ + b|1⟩`:

1. You get `0` with probability `|a|²` and `1` with probability `|b|²` (the **Born rule**).
2. The qubit **collapses** to what you saw: after reading `1`, it *is* `|1⟩`. The superposition
   is gone, and measuring again gives the same answer.

So measurement is the one operation in a circuit that cannot be undone. It turns quantum
information into an ordinary bit.

In CLIQ, `MEASURE [0]` measures qubit 0 in the middle of a circuit:

[`examples/04-measurement/collapse.cliq`](examples/04-measurement/collapse.cliq):

```cliq
# Make a coin, look at it, and see the state collapse
H [0]
MEASURE [0]
```

```text
$ cliq collapse.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/2: L3: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

Run it a few times (`rrun` resets and runs again): sometimes the state ends as `|0⟩`, sometimes
as `|1⟩`, never as a mix. To get repeatable runs, set `CLIQ_SEED` (for example
`CLIQ_SEED=7 cliq collapse.cliq`).

## 4.2 Measuring one qubit of several

Measuring one qubit collapses only the part of the state that depends on it. In this state,
qubit 0 is a coin and qubit 1 is a loaded coin:

[`examples/04-measurement/partial.cliq`](examples/04-measurement/partial.cliq):

```cliq
# Measure qubit 0; qubit 1 keeps its superposition
H [0]
Ry(pi/3) [1]
MEASURE [0]
```

```text
$ cliq partial.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L3: Ry(pi/3) C[] T[1]
New State Vector:
  |00⟩ : 0.6124 (P = 0.375000)
  |01⟩ : 0.3536 (P = 0.125000)
  |10⟩ : 0.6124 (P = 0.375000)
  |11⟩ : 0.3536 (P = 0.125000)
--> Applying Step 3/3: L4: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |10⟩ : 0.8660 (P = 0.750000)
  |11⟩ : 0.5000 (P = 0.250000)
Final State Vector:
  |10⟩ : 0.8660 (P = 0.750000)
  |11⟩ : 0.5000 (P = 0.250000)

cliq> exit
Exiting.
```

After the measurement, qubit 0 is fixed but qubit 1 still has both of its amplitudes. (In
chapter 5 you will meet states where measuring one qubit **does** fix the other one.)

`show 1` in the prompt prints the chances for qubit 1 alone, without measuring anything.

## 4.3 Doing something with the result

A measured bit can decide what the circuit does next, with an `if` block:

[`examples/04-measurement/if.cliq`](examples/04-measurement/if.cliq):

```cliq
# Measure a coin; if it showed 1, flip qubit 1 too
H [0]
MEASURE [0]
if [0] == 1:
    X [1]
endif
```

```text
$ cliq if.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L3: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |10⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/3: L4: IF [0] == 1 (1 operations)
Condition met for L4: IF [0] == 1 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L5: X C[] T[1]
New State Vector:
  |11⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |11⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

`if [0] == 1:` reads the last measurement of qubit 0. Conditions can be combined with `and`
and `or`, and `while` repeats a block; see the
[Walkthrough, chapter 8](../docs/WALKTHROUGH.md#8-measuring-and-making-decisions).
This "measure, then decide" pattern is how teleportation (chapter 6) and error correction
(chapter 10) work.

## 4.4 Measuring in another basis

`MEASURE` asks one question: "0 or 1?". It cannot tell `|+⟩` from `|−⟩`: both give a fair coin.
To ask "plus or minus?", turn the question around first. `H` sends `|+⟩` to `|0⟩` and `|−⟩` to
`|1⟩`, so `H` followed by `MEASURE` tells them apart every time. This is called measuring in
the **X basis**, and it is exercise 4.3.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 4.1 | [`4.1-reset.cliq`](exercises/04-measurement/4.1-reset.cliq) | Whatever state the qubit is in, end with `\|0⟩`. |
| 4.2 | [`4.2-random-number.cliq`](exercises/04-measurement/4.2-random-number.cliq) | A random number from 0 to 3. |
| 4.3 | [`4.3-plus-minus-basis.cliq`](exercises/04-measurement/4.3-plus-minus-basis.cliq) | Read `\|+⟩` as 0 and `\|−⟩` as 1. |

For 4.1 and 4.3 the checker prepares the starting state, and it runs your circuit 200 times
with different measurement results, so a circuit that works only when the coin lands one way
will not pass.

Exercise 4.1 is a real thing: hardware needs to **reset** a qubit to reuse it. No gate can do
it alone, because gates are reversible and a reset forgets the old state. Measurement can.

## Summary

* Measuring gives `0` or `1` with probabilities `|a|²` and `|b|²`, and collapses the qubit to
  that answer.
* Measuring one qubit leaves the others' superposition alone (unless they are entangled).
* `if [q] == 1:` ... `endif` acts on a measurement result.
* To measure in the `|+⟩`/`|−⟩` basis, apply `H` first.
