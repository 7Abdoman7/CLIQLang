# 8. Grover's search

[Contents](README.md) · Previous: [7. Oracles](07-oracles.md) · Next: [9. The quantum Fourier transform](09-qft.md)

**The problem:** among `N` possible answers, one is marked by an oracle (chapter 7). Find it.
Classically you try answers one by one, about `N/2` tries on average. **Grover's algorithm**
needs only about `(π/4)·√N` oracle calls: 1 for `N = 4`, 2 for `N = 8`, 25 for `N = 1000`.

## 8.1 The idea: amplify the marked answer

Start with every answer equally likely (an `H` on each input qubit). Then repeat two steps:

1. **Oracle.** With the answer qubit in `|−⟩`, the oracle flips the **sign** of the marked
   answer (phase kickback, section 7.2). Its probability is unchanged so far.
2. **Diffuser.** Reflect every amplitude about the average amplitude. The marked answer's
   amplitude was below the average (it is negative), so the reflection sends it far above;
   all the others shrink a little.

Each round moves some probability from the wrong answers to the right one. With 2 input qubits
(`N = 4`), one round is exactly enough: the marked answer ends with probability 1.

## 8.2 Building the diffuser

"Reflect about the average" sounds complicated, but it is:

```text
H on every input  ·  flip the sign of |00...0⟩  ·  H on every input
```

(Recall from section 3.5 that `H ... H` does something "in the other picture". `|00...0⟩` in
the `H` picture is the even superposition, which is the "average" direction.)

Flipping the sign of `|00...0⟩` alone: `X` on every input turns `|00...0⟩` into `|11...1⟩`, a
controlled `Z` flips the sign of `|11...1⟩`, and `X` on every input again. CLIQ has no `CZ`
written as one name, but `Z [0] [1]` is a controlled Z, and so is `H [1]`, `X [0] [1]`, `H [1]`
(an `X` in the `H` picture is a `Z`).

Here is the oracle half for 2 inputs, with the secret `10`:

[`examples/08-grover/grover-oracle.cliq`](examples/08-grover/grover-oracle.cliq):

```cliq
# Grover, first half: the oracle marks 10 with a minus sign
X [2]
H [2]
H [0,1]
ORACLE [0,1] [2] b[10]
```

```text
$ cliq grover-oracle.cliq
cliq> frun
Time elapsed: 0.005 ms (0.000 s)

cliq> state
Current step: 5/5
Next operation: L5: X C[0,1] T[2]
State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : -0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : -0.3536 (P = 0.125000)
  |101⟩ : 0.3536 (P = 0.125000)
  |110⟩ : 0.3536 (P = 0.125000)
  |111⟩ : -0.3536 (P = 0.125000)

cliq> show 0,1
|00> 0.250000
|01> 0.250000
|10> 0.250000
|11> 0.250000

cliq> exit
Exiting.
```

`show 0,1` gives the chances for the two input qubits alone: still 1/4 each. The sign is there
(on the `|10x⟩` rows) but invisible. The diffuser makes it visible; that is exercise 8.1.

## 8.3 More rounds

With more qubits one round is not enough. The best number of rounds is about `(π/4)·√N`; for
3 input qubits that is 2 rounds, giving the marked answer a probability of about 0.95. A
`for` loop repeats the rounds (see the
[Walkthrough, chapter 9](../docs/WALKTHROUGH.md#9-loops)):

```text
for [2]:
    ...oracle...
    ...diffuser...
endfor
```

Too many rounds overshoot: the probability goes back down. Try 3 or 4 rounds in exercise 8.2
and watch it fall.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 8.1 | [`8.1-grover-2.cliq`](exercises/08-grover/8.1-grover-2.cliq) | Find the marked answer among 4, with certainty. |
| 8.2 | [`8.2-grover-3.cliq`](exercises/08-grover/8.2-grover-3.cliq) | Find the marked answer among 8, with probability at least 0.9. |

The checker tries every possible secret in 8.1 and four secrets in 8.2.

## Summary

* Grover finds a marked item among `N` in about `(π/4)·√N` oracle calls.
* Each round: the oracle flips the marked sign, the diffuser reflects about the average.
* Diffuser = `H` on all, flip the sign of `|0...0⟩` (via `X`s and a controlled `Z`), `H` on all.
* Stop at the right number of rounds: more rounds can make it worse.
