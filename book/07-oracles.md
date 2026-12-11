# 7. Oracles: Deutsch-Jozsa and Bernstein-Vazirani

[Contents](README.md) · Previous: [6. Teleportation](06-teleportation.md) · Next: [8. Grover's search](08-grover.md)

Now for the first algorithms that beat a classical computer. Both answer a question about a
hidden function with a single call to it, where a classical computer needs many.

## 7.1 Functions as circuits

An **oracle** is a black box that computes a function `f(x)` of some input bits. A quantum
circuit cannot just overwrite its input with the answer (that would not be reversible), so the
oracle works like this: it flips an extra **answer qubit** when `f(x) = 1`.

```text
|x⟩|y⟩  →  |x⟩|y XOR f(x)⟩
```

In CLIQ, `ORACLE [inputs] [answer] [marked inputs]` builds such a box for any `f`: it flips
the answer qubit for the inputs you list. `ORACLE [0,1,2] [3] b[011,101]` flips qubit 3 when
qubits 0 to 2 read `011` or `101`. Plain gates are oracles too: `X [0] [3]` is the oracle for
`f(x) = x0`. See the [Walkthrough, chapter 12](../docs/WALKTHROUGH.md#12-ask-a-question-oracle).

## 7.2 Phase kickback

Here is the key trick. Put the answer qubit in `|−⟩` instead of `|0⟩`. Flipping `|−⟩` gives
`−|−⟩`, so the oracle does not change the answer qubit at all; it multiplies the state by `−1`
when `f(x) = 1`:

```text
|x⟩|−⟩  →  (−1)^f(x) |x⟩|−⟩
```

The answer has been "kicked back" into the **phase** of the input. And with the input in a
superposition of every `x`, one call to the oracle marks every input at once:

[`examples/07-oracles/kickback.cliq`](examples/07-oracles/kickback.cliq):

```cliq
# Phase kickback: f marks the input 11 with a minus sign
X [2]
H [2]
H [0,1]
ORACLE [0,1] [2] b[11]
```

```text
$ cliq kickback.cliq
cliq> frun
Time elapsed: 0.008 ms (0.000 s)

cliq> state
Current step: 4/4
Next operation: L5: X C[0,1] T[2]
State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : -0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : -0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)

cliq> exit
Exiting.
```

Read the rows in pairs. The last digit is the answer qubit, in `|−⟩`, so for each input `x`
the rows `|x0⟩` and `|x1⟩` show `+` then `−`. Except for `x = 11`: there the pair reads `−`
then `+`. The whole input `11` picked up a minus sign, and the answer qubit is unchanged. A phase is
invisible to a measurement, so this alone tells us nothing. The algorithms below use
interference (chapter 2) to turn those phases into an answer.

## 7.3 Deutsch-Jozsa

**The promise:** `f` takes `n` bits and is either **constant** (the same answer for every
input) or **balanced** (0 for exactly half of the inputs, 1 for the other half). Which is it?

A classical computer may need `2ⁿ⁻¹ + 1` calls to be sure. The quantum algorithm needs one:

1. Answer qubit in `|−⟩`, inputs in `|+...+⟩` (an `H` on each).
2. Call the oracle once.
3. `H` on each input again, and measure the inputs.

If `f` is constant, the phases are all equal (a global phase), the last `H`s undo the first
ones and you read `00...0` every time. If `f` is balanced, half the signs are flipped, and the
amplitude of `00...0`, which is the average of all the signs, is exactly zero. So: "all zeros"
means constant, anything else means balanced.

## 7.4 Bernstein-Vazirani

**The promise:** `f(x) = s·x mod 2` for a secret bit string `s`: it adds up (XOR) the bits of `x`
where `s` has a 1. Find `s`.

Classically you need `n` calls (try `x = 100`, `010`, `001`). Quantumly, the **same circuit** as
Deutsch-Jozsa reads out `s` in one call, because `H` on every qubit turns the phase pattern
`(−1)^(s·x)` into the basis state `|s⟩`.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 7.1 | [`7.1-deutsch-jozsa.cliq`](exercises/07-oracles/7.1-deutsch-jozsa.cliq) | Read `000` exactly when `f` is constant. |
| 7.2 | [`7.2-bernstein-vazirani.cliq`](exercises/07-oracles/7.2-bernstein-vazirani.cliq) | Read the secret `s` with one oracle call. |

In both, the oracle is the line marked `# <- cliq check swaps this line`. Build your circuit
around it. The checker swaps in its own oracles (two constant and three balanced functions in
7.1, five different secrets in 7.2), so a circuit that only works for the example oracle in
the file will not pass. To try your own, edit that line and keep the marker comment.

## Summary

* An oracle flips an answer qubit when `f(x) = 1`. `ORACLE` builds one for any `f`.
* With the answer qubit in `|−⟩`, the oracle writes `f` into phases: phase kickback.
* `H`s, one oracle call, `H`s: Deutsch-Jozsa tells constant from balanced, and
  Bernstein-Vazirani reads the secret string, each in a single call.
