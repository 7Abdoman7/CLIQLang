# 10. Noise and error correction

[Contents](README.md) · Previous: [9. The quantum Fourier transform](09-qft.md) · Next: [11. VQE](11-vqe.md)

Real qubits are fragile. Stray heat, imperfect pulses and leaky wiring all nudge the state a
little, gate after gate. This chapter shows what noise does to a circuit, and how to protect a
qubit from it with an **error-correcting code**.

## 10.1 Kinds of noise

Most noise on one qubit can be described as an accidental gate that happens with some
probability:

* a **bit flip**: an unwanted `X`,
* a **phase flip**: an unwanted `Z` (invisible to a measurement on its own, but it ruins
  interference, see chapter 2),
* **depolarizing** noise: a random `X`, `Y` or `Z`,
* **amplitude damping**: `|1⟩` slowly leaks to `|0⟩`, like a battery running down,
* **readout error**: the qubit is fine, but the measurement reports the wrong answer.

CLIQ can add each of these to a circuit with a `NOISE` line at the top (see the
[Walkthrough, chapter 13](../docs/WALKTHROUGH.md#13-a-shaky-computer-noise)). Here is a Bell
pair where every gate has a 5% chance of an accidental bit flip on each of its qubits, controls
included:

[`examples/10-noise/noisy-bell.cliq`](examples/10-noise/noisy-bell.cliq):

```cliq
# A Bell pair on a noisy machine: 5% bit flips after each gate
NOISE BITFLIP = 0.05
H [0]
X [0] [1]
```

```text
$ cliq noisy-bell.cliq
Bit flip probability set to: 0.05000000074505806

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  00         457      0.457000
  11         449      0.449000
  01          55      0.055000
  10          39      0.039000

cliq> exit
Exiting.
```

Without noise, `01` and `10` never happen (chapter 5). Now they show up about one time in ten.
Change the probability, or try `NOISE PHASEFLIP = 0.05`, and see which results change. (A
phase flip on a Bell pair changes no counts at all: can you explain why?)

### Some gates are worse than others

On real chips a two-qubit gate usually goes wrong more often than a one-qubit gate. Name the gate
to give it its own rate:

```cliq
# Only the CNOT is noisy
NOISE BITFLIP CNOT = 0.05
H [0]
X [0] [1]
```

Here `⟨Z0 Z1⟩` is 0.81, the same as with noise on every gate: a bit flip on qubit 0 just after
`H` changes nothing, because that qubit is already half 0 and half 1. You can name a qubit too
(`NOISE BITFLIP [1] = 0.05`), and keep all the rates of a machine in a file
([Walkthrough, chapter 13](../docs/WALKTHROUGH.md#13-a-shaky-computer-noise)).

### Waiting costs too

A qubit goes wrong even when nothing is done to it. **T1** is the time a 1 lasts before it falls
to 0: after T1, only about 37 out of 100 are left. Here the gate `I`, which does nothing, is made
to last that long:

```cliq
# A 1 that fades while it waits
NOISE T1 = 100us
NOISE TIME I = 100us
X [0]
I [0]
```

```text
$ cliq fade.cliq --density --expect Z0
<Z0> = 0.264476522833
```

`⟨Z0⟩` is -1 for a sure 1 and +1 for a sure 0. So 0.26 means that most of the qubits have
already fallen. This is why short circuits do better on real chips. (`NOISE T2`, `IDLE`, errors
on two qubits at once and channels of your own are in the
[Walkthrough, chapter 13](../docs/WALKTHROUGH.md#noise-that-takes-time-t1-and-t2).)

## 10.2 The idea of a code: repetition

The oldest trick against noise is to say things more than once. To send a bit over a noisy
line, send it three times (`0` → `000`) and take a majority vote: one flipped copy is
outvoted.

Quantum states seem to forbid this: no-cloning (section 6.1) says `|ψ⟩` cannot be copied into
`|ψ⟩|ψ⟩|ψ⟩`. But we do not need copies of the state. We need the **basis states** repeated:

```text
a|0⟩ + b|1⟩   →   a|000⟩ + b|111⟩
```

That is two CNOTs from qubit 0 onto qubits 1 and 2, and it is allowed: it is an entangled
state, not three copies.

## 10.3 Finding the error without looking at the data

If one qubit gets flipped, say qubit 1, the state becomes `a|010⟩ + b|101⟩`. Measuring the
qubits would destroy `a` and `b`. Instead, we ask only a **parity question**: do qubit 0 and
qubit 1 agree? do qubit 0 and qubit 2 agree? These answers are the same for both parts of the
superposition, so they reveal **which** qubit flipped without revealing anything about `a` and
`b`. The answers are called the **syndrome**.

| Error | `q0 XOR q1` | `q0 XOR q2` |
|---|---|---|
| none | 0 | 0 |
| X on qubit 0 | 1 | 1 |
| X on qubit 1 | 1 | 0 |
| X on qubit 2 | 0 | 1 |

Running the two encoding CNOTs again writes exactly these two parities into qubits 1 and 2.
Then qubit 0 needs fixing only when **both** are 1, and a Toffoli `X [1,2] [0]` does just that.
No measurement needed. That is exercise 10.1.

## 10.4 Phase flips

A phase flip turns `|+⟩` into `|−⟩` and back: it is a bit flip in the `H` picture (section
3.5). So the phase-flip code is the bit-flip code with an `H` on every qubit after encoding and
before decoding. That is exercise 10.2.

Real codes go further. **Shor's 9-qubit code** nests the two codes to fix any single-qubit
error, and the **surface code** used by today's hardware arranges many qubits on a grid. They
all run on the same idea: measure parities, never the data.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 10.1 | [`10.1-bit-flip-code.cliq`](exercises/10-noise/10.1-bit-flip-code.cliq) | Protect qubit 0 from one `X` error. |
| 10.2 | [`10.2-phase-flip-code.cliq`](exercises/10-noise/10.2-phase-flip-code.cliq) | Protect qubit 0 from one `Z` error. |

The error is the line marked `# <- cliq check swaps this line`, between your encoder and your
decoder. The checker tries five messages on qubit 0, each with no error and with an error on
each of the three qubits: 20 tests.

## Going further: repeatable noise

The prompt gives the same noisy table every time you open a file. To try other accidents, and to
be able to get them back, set `CLIQ_SEED`: `CLIQ_SEED=7 cliq noisy-bell.cliq`. Then `run 1000`
prints the same counts as `cliq noisy-bell.cliq --json --shots 1000 --seed 7`, and seed 8 gives
another table.

## Going further: exact noise

`run <shots>` samples noise: each run is one lucky or unlucky history. To get the exact average
with no sampling, give CLIQ `--density`: it follows the mixture of all histories (a *density
matrix*) at once. For the noisy Bell pair from the start of this chapter:

```text
$ cliq noisy-bell.cliq --density --expect "Z0 Z1"
<Z0 Z1> = 0.809999997318
```

A perfect Bell pair gives `⟨Z0 Z1⟩ = 1` (the qubits always agree). The 5% bit flips after each
gate drag it down to 0.81, because now and then they leave the two qubits disagreeing. (After the
CNOT either qubit can flip, and each of the two chances multiplies the 1 by 0.9.) A single
sampled run, `cliq noisy-bell.cliq --expect "Z0 Z1"`, only ever shows one history, so it prints
1 or -1 and you would need many runs to see 0.81. `--density` works up to 13 qubits; add `--json`
to see the `purity` (1 for a clean state, lower as noise mixes it).

## 10.5 Numbers from a real chip

You can borrow the errors of a real IBM chip without an account:

```cliq
# The Bell pair with the errors of IBM's ibm_fez
NOISE FROM ibm_fez
H [0]
CNOT [0,1]
```

`cliq noise` shows what they do:

```text
$ cliq noise bell-fez.cliq
Noise report: 2 qubit(s), qubit 0 leftmost, exact, by the density matrix
  noise of ibm_fez: data of 2025-02-26 (a snapshot, not today's machine)
  layout on ibm_fez, chosen to need few SWAPs and not by error rates: MAP 0->0, 1->1
  7 of the 176 links of ibm_fez are broken or not measured and are routed around

  result   ideal    noisy
  00      0.5000   0.4921
  11      0.5000   0.4776
  01      0.0000   0.0155
  10      0.0000   0.0147

Total variation distance  0.0302
Hellinger fidelity        0.9697
State fidelity            0.9874  (before the readout)

What hurts most (fidelity gained with it off):
  readout errors of ibm_fez       +0.0225   state +0.0000
  gate errors of ibm_fez          +0.0059   state +0.0097
  relaxation of ibm_fez (T1, T2)  +0.0015   state +0.0028
The gains need not add up to what all the noise costs: errors overlap.
```

Read it from the top. A perfect Bell pair only gives `00` and `11`; here about 3 runs in 100 give
`01` or `10`. The list at the bottom says why: on this chip, **reading** the qubits goes wrong more
often than the gates do. That is a reason real experiments correct readout errors first.

The report works in the [playground](https://cliqlang.org/playground/) too, in its Noise tab, up
to 14 qubits. On your computer it takes wider circuits, with fewer shots the wider they are.

The numbers are a snapshot from the day printed, not today's machine. The
[Walkthrough, chapter 13](../docs/WALKTHROUGH.md#13-a-shaky-computer-noise) says exactly what is
modelled and what is simplified.

## 10.6 Taking noise back out

You cannot switch the noise of a real machine off, but you can correct a value afterwards. Here
is a noisy Bell pair again:

```cliq
# A noisy Bell pair
NOISE DEP = 0.05
NOISE MEAS_ERROR = 0.04
H [0]
CNOT [0,1]
```

```text
$ cliq bell.cliq --expect "Z0 Z1" --mitigate readout,zne --seed 1
<Z0 Z1> with noise, 4096 shots per term (seed 1)
  ideal        1.000000
  raw          0.740234 +- 0.010505
  mitigated    0.971486 +- 0.030297   (readout inversion and zero-noise extrapolation at 1, 3, 5)
  noise run  1x 0.874568, 3x 0.710154, 5x 0.584968
```

A perfect pair gives 1; the noisy one gives 0.74. Two tricks bring it to 0.97:

* **Readout inversion.** You know each qubit is read wrong 4% of the time, so you can work out
  what must have been there.
* **Zero-noise extrapolation.** Replace every gate `G` by `G G^-1 G`: the circuit does the same
  thing with three times the noise. Measure at 1, 3 and 5 times, and follow the trend back to 0.

Look at the `+-`: the corrected value is less certain than the raw one. Mitigation is not free.
It also works at the `cliq>` prompt (`mitigate zne Z0 Z1`) and in the playground's Mitigate tab.

**Large circuits.** Noise also runs on `--backend stabilizer` and `--backend mps`, one random
history per shot: a noisy GHZ state on 60 qubits is no problem
([Walkthrough, chapter 13](../docs/WALKTHROUGH.md#noise-on-large-circuits)).

## 10.7 The real thing

A real chip has noise of its own, so the way to see it is to run the Bell pair there and compare
with your model. `cliq run noisy-bell.cliq --device ionq:simulator` is free but noiseless;
an IBM or Amazon Braket device shows the real thing. (`NOISE` lines are not sent: the hardware's
noise replaces them, and `cliq` says so.) Begin with `--dry-run` and `cliq estimate`, which cost
nothing ([Walkthrough, chapter 19](../docs/WALKTHROUGH.md#19-real-quantum-hardware)).

## Summary

* `cliq noise FILE` compares ideal and noisy results and ranks the sources of noise;
  `NOISE FROM ibm_fez` brings in a real chip's errors (a dated snapshot).
* `--mitigate` takes noise back out of an average value, at the price of a larger error bar.
* Noise is accidental gates: bit flips, phase flips, damping, readout errors. `NOISE` adds them
  to a CLIQ circuit; `run <shots>` shows the effect.
* The bit-flip code stores `a|000⟩ + b|111⟩`, finds the error from parities, and fixes it with
  a Toffoli.
* The phase-flip code is the same in the `H` picture.
