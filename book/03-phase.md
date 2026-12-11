# 3. Phase and rotations

[Contents](README.md) · Previous: [2. Superposition](02-superposition.md) · Next: [4. Measurement](04-measurement.md)

Chapter 2 showed that a minus sign in an amplitude changes what happens next, even though a
measurement cannot see it. That sign is a **phase**. This chapter is about the gates that set
phases and the gates that turn a qubit by any angle.

## 3.1 Phase gates

The amplitudes of a qubit are **complex numbers**: each one has a size and a direction (an
angle). The size sets the probability. The direction is the phase. A minus sign is a phase of
half a turn; multiplying by `i` is a quarter turn.

The phase gates leave `|0⟩` alone and turn the phase of the `|1⟩` part:

| Gate | Multiplies the `\|1⟩` part by | Turn |
|---|---|---|
| `Z` | −1 | half |
| `S` | i | quarter |
| `T` | e^(iπ/4) | eighth |
| `P(θ)` | e^(iθ) | any angle θ |

`Sdg` and `Tdg` turn the other way. Two `T` make an `S`, and two `S` make a `Z`.

[`examples/03-phase/phases.cliq`](examples/03-phase/phases.cliq):

```cliq
# Phase gates change signs and i's, never the chances
H [0]
Z [0]
S [0]
```

```text
$ cliq phases.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L3: Z C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : -0.7071 (P = 0.500000)
--> Applying Step 3/3: L4: S C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : -0.7071i (P = 0.500000)
Final State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : -0.7071i (P = 0.500000)

cliq> exit
Exiting.
```

Watch the `P = ...` column: it never changes. Only the amplitudes turn.

## 3.2 Global and relative phase

If you multiply the **whole** state by the same phase (say `−1`), nothing you can ever measure
changes. That is a **global phase**, and it does not matter. CLIQ's checker ignores it too:
`−|1⟩` counts as `|1⟩`.

What matters is the **relative** phase between the parts: `|+⟩ = (|0⟩ + |1⟩)/√2` and
`|−⟩ = (|0⟩ − |1⟩)/√2` are different states, because `H` turns one into `|0⟩` and the other
into `|1⟩`.

## 3.3 The Bloch sphere picture

A handy picture of one qubit is a point on a sphere, the **Bloch sphere**:

* `|0⟩` is the north pole and `|1⟩` the south pole.
* The equator holds the even superpositions: `|+⟩` in front, `|−⟩` at the back, and
  `(|0⟩ ± i|1⟩)/√2` on the sides.
* The height of the point sets the probabilities; the direction around the equator is the
  relative phase.

Every one-qubit gate is a rotation of this sphere. `X` is half a turn around the X axis (north
and south swap), `Z` is half a turn around the up-down Z axis (front and back swap), and `H` is
half a turn around the diagonal between X and Z, which is why it swaps the poles with the
equator.

## 3.4 Rotation gates

`Rx(θ)`, `Ry(θ)` and `Rz(θ)` turn the sphere by any angle `θ` (in radians: `pi` is half a turn)
around the X, Y or Z axis. The most useful one for us is `Ry`, because it gives real, positive
amplitudes:

```text
Ry(θ)|0⟩ = cos(θ/2)|0⟩ + sin(θ/2)|1⟩
```

So `Ry(pi)` is a full flip to `|1⟩`, `Ry(pi/2)` makes `|+⟩`, and any angle in between makes a
"loaded coin":

[`examples/03-phase/loaded.cliq`](examples/03-phase/loaded.cliq):

```cliq
# A coin that shows 1 about 15% of the time
Ry(pi/4) [0]
```

```text
$ cliq loaded.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/1: L2: Ry(pi/4) C[] T[0]
New State Vector:
  |0⟩ : 0.9239 (P = 0.853553)
  |1⟩ : 0.3827 (P = 0.146447)
Final State Vector:
  |0⟩ : 0.9239 (P = 0.853553)
  |1⟩ : 0.3827 (P = 0.146447)

cliq> run 1000
Shots: 1000
Qubits: 1
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  0         852      0.852000
  1         148      0.148000

cliq> exit
Exiting.
```

`sin(π/8)² ≈ 0.146`, so about 146 ones in 1000 shots.

`Rz(θ)` turns the phase, like `P(θ)` (they differ only by a global phase). `Rx(θ)` mixes both
size and phase. The [Walkthrough, section 7.5](../docs/WALKTHROUGH.md#75-rotation-gates-gates-with-an-angle)
lists every way to write an angle, and [section 7.6](../docs/WALKTHROUGH.md#76-more-standard-gates)
the other standard gates (`SX`, `U3`, ...).

## 3.5 Changing basis

Here is a trick you will use all through the book. `H` swaps the Z picture (`|0⟩`, `|1⟩`) with
the X picture (`|+⟩`, `|−⟩`). So a gate sandwiched between two `H` gates does "the same thing in
the other picture". `Z` swaps `|+⟩` and `|−⟩`, so `H Z H` swaps `|0⟩` and `|1⟩`: it is an `X`.
That is exercise 3.3.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 3.1 | [`3.1-plus-to-minus.cliq`](exercises/03-phase/3.1-plus-to-minus.cliq) | Turn `\|+⟩` into `\|−⟩` with phase gates only. |
| 3.2 | [`3.2-loaded-coin.cliq`](exercises/03-phase/3.2-loaded-coin.cliq) | Make a qubit that reads 1 one time in four. |
| 3.3 | [`3.3-x-from-hz.cliq`](exercises/03-phase/3.3-x-from-hz.cliq) | Build an `X` gate out of `H` and `Z`. |
| 3.4 | [`3.4-plus-i.cliq`](exercises/03-phase/3.4-plus-i.cliq) | Make `(\|0⟩ + i\|1⟩)/√2`. |

In 3.1, the checker prepares `|+⟩` for you before running your circuit. Some exercises allow
only certain gates; the checker tells you if a line uses one that is not allowed.

## Summary

* Amplitudes are complex numbers; their direction is the phase. Phases change no probability
  by themselves, but they decide how amplitudes interfere.
* A global phase never matters. A relative phase does.
* `Z`, `S`, `T`, `P(θ)` set phases; `Rx`, `Ry`, `Rz` rotate the Bloch sphere by any angle.
* `Ry(θ)|0⟩ = cos(θ/2)|0⟩ + sin(θ/2)|1⟩`.
* `H ... H` turns a Z-picture gate into an X-picture gate.
