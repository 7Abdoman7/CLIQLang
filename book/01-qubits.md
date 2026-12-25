# 1. Qubits and the X gate

[Contents](README.md) · Next: [2. Superposition](02-superposition.md)

In this chapter you meet the qubit, write your first circuit, and learn to read the state that
CLIQ prints. By the end you will flip qubits on purpose and write numbers into a quantum
register.

## 1.1 Bits and qubits

A normal computer stores information in **bits**. A bit is either `0` or `1`, and that is all
there is to know about it.

A quantum computer stores information in **qubits**. A qubit can also be `0` or `1`, which we
write with a funny bracket called a *ket*:

* `|0⟩` is the qubit "zero",
* `|1⟩` is the qubit "one".

The bracket is just a label that says "this is a quantum state". So far a qubit looks exactly
like a bit. The difference (superposition) comes in chapter 2. First you need to be able to
make and read the plain states.

Every qubit in CLIQ starts as `|0⟩`.

## 1.2 Your first circuit

A quantum program is called a **circuit**: a list of **gates**, applied one after another to
the qubits. Gates are the quantum version of logic operations like NOT and AND.

The simplest gate is `X`, the quantum NOT. It turns `|0⟩` into `|1⟩` and `|1⟩` into `|0⟩`.
A gate line in CLIQ is the gate's name followed by the qubit numbers in square brackets:

[`examples/01-qubits/flip.cliq`](examples/01-qubits/flip.cliq):

```cliq
# Flip qubit 0 from |0> to |1>
X [0]
```

Run it with `cliq flip.cliq`, and type `run` at the `cliq>` prompt:

```text
$ cliq flip.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/1: L2: X C[] T[0]
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

The line `|1⟩ : 1.000 (P = 1.000000)` says: the qubit is in state `|1⟩`, its **amplitude** is
1, and the **probability** of reading `1` is 1 (certain). You will learn what amplitudes are
in chapter 2. For now, "1.000" means "all of it".

> **How to run a file.** `cliq flip.cliq` opens the circuit in the `cliq>` prompt. Useful
> commands: `run` applies every gate and shows each step, `f` applies the next gate, `b`
> undoes one, `frun` runs what is left without printing the steps, `state` shows
> the state, `draw` draws the circuit, `recompile` reloads the file after you edit it, and
> `exit` quits. The [Walkthrough, chapter 6](../docs/WALKTHROUGH.md#6-the-cliq-prompt-every-command)
> lists them all.

## 1.3 Several qubits

With more than one qubit, CLIQ writes the whole register in one ket, **qubit 0 first**. So
`|100⟩` means qubit 0 is 1, qubit 1 is 0 and qubit 2 is 0. You can read it as the binary
number 100, which is 4.

A gate can act on several qubits at once: `X [0,2]` flips qubit 0 **and** qubit 2. The number
of qubits in a circuit is set by the highest qubit number you use.

[`examples/01-qubits/register.cliq`](examples/01-qubits/register.cliq):

```cliq
# Three qubits: flip qubit 1, then qubits 0 and 2
X [1]
X [0,2]
```

Step through it with `f` to watch each gate work:

```text
$ cliq register.cliq
cliq> f
--> Applying Step 1/2: L2: X C[] T[1]
New State Vector:
  |010⟩ : 1.000 (P = 1.000000)

cliq> f
--> Applying Step 2/2: L3: X C[] T[0,2]
New State Vector:
  |111⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

After the first step the register is `|010⟩` (the number 2), after the second it is `|111⟩`
(the number 7).

## 1.4 Gates are reversible

Applying `X` twice gets you back where you started: `X` undoes itself. This is true of every
quantum gate: each one can be undone by some other gate. Quantum circuits never throw
information away (until you measure, in chapter 4). That is why there is no quantum "AND"
that turns two bits into one; you will see how quantum computers get around that in
chapter 5.

## 1.5 How the exercises work

Each exercise is a starter file in [`exercises/`](exercises/). Open it in your editor: the
comments at the top say what to build, and a marked line shows where your gates go.

1. Write your circuit in the file.
2. Try it with `cliq <file>` and `frun` / `state`, as above.
3. Grade it with `cliq check <file>`.

Here is what the checker says about an empty starter, and about a wrong answer:

```text
$ cliq check 1.2-five.cliq
Exercise 1.2: Write the number 5
✗ Not yet.
  The circuit has no gates yet. Write your answer below the comments in the file.
Hint 1 of 2: 5 in binary with three digits is 101. Qubit 0 is the leftmost digit.
  (cliq check 1.2-five.cliq --hint 2 for the next one)
```

```cliq
# exercise: 1.2
X [1,2]
```

```text
$ cliq check five-wrong.cliq
Exercise 1.2: Write the number 5
✗ Not yet.
  Expected the state:
      |101⟩ : 1.000 (P = 1.0000)
  Your circuit gives:
      |011⟩ : 1.000 (P = 1.0000)
Hint 1 of 2: 5 in binary with three digits is 101. Qubit 0 is the leftmost digit.
  (cliq check five-wrong.cliq --hint 2 for the next one)
```

The checker shows what it wanted, what your circuit made, and a first hint. Ask for more hints
with `--hint 2`, `--hint 3`, and so on. Solutions are in [`solutions/`](solutions/), but try
first: you learn the most from the attempts that fail.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 1.1 | [`1.1-flip.cliq`](exercises/01-qubits/1.1-flip.cliq) | Make qubit 0 `\|1⟩`. |
| 1.2 | [`1.2-five.cliq`](exercises/01-qubits/1.2-five.cliq) | Write the number 5 into three qubits. |
| 1.3 | [`1.3-flip-all.cliq`](exercises/01-qubits/1.3-flip-all.cliq) | Turn **any** two-qubit input into its opposite. |

Exercise 1.3 is different from the first two. The checker does not just start from `|00⟩`: it
runs your circuit on every input (`|00⟩`, `|01⟩`, `|10⟩`, `|11⟩`) and checks each output.
In other words, it checks that you built a **gate**, not just a state.

## Summary

* A qubit is `|0⟩` or `|1⟩` (and, from the next chapter, more). Qubits start as `|0⟩`.
* CLIQ writes a register with qubit 0 first: `|100⟩` means qubit 0 is 1.
* `X` flips a qubit. `X [0,2]` flips several. Every gate can be undone.
