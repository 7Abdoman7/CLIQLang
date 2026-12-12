# 5. Entanglement

[Contents](README.md) · Previous: [4. Measurement](04-measurement.md) · Next: [6. Teleportation](06-teleportation.md)

Two qubits can share a state that neither of them has on its own. Measuring one then tells you
about the other, however far apart they are. This is **entanglement**, and every algorithm from
here on depends on it.

## 5.1 Controlled gates

A **controlled** gate acts on its target qubit only when its control qubit is `1`. In CLIQ you
write the controls in a first list and the targets in a second: `X [0] [1]` means "flip qubit
1 if qubit 0 is 1". This gate is called **CNOT** (controlled NOT). On the four basis states:

| Input | Output of `X [0] [1]` |
|---|---|
| `\|00⟩` | `\|00⟩` |
| `\|01⟩` | `\|01⟩` |
| `\|10⟩` | `\|11⟩` |
| `\|11⟩` | `\|10⟩` |

Qubit 1 becomes `q0 XOR q1`. Any gate can be controlled, and by more than one qubit:
`X [0,1] [2]` is the **Toffoli** gate (flip qubit 2 when qubits 0 **and** 1 are 1), and
`P(pi/2) [0] [1]` is a controlled phase. See the
[Walkthrough, section 7.3](../docs/WALKTHROUGH.md#73-controls-toffoli-and-swap).

The Toffoli gate is how quantum circuits compute AND without losing information: it writes
`a AND b` into a third qubit and keeps `a` and `b`.

## 5.2 A Bell pair

Put qubit 0 in superposition, then use it as the control of a CNOT:

[`examples/05-entanglement/bell.cliq`](examples/05-entanglement/bell.cliq):

```cliq
# Two qubits that always agree
H [0]
X [0] [1]
```

```text
$ cliq bell.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/2: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  00         529      0.529000
  11         471      0.471000

cliq> exit
Exiting.
```

The state is `(|00⟩ + |11⟩)/√2`, a **Bell pair**. Each qubit on its own is a fair coin, yet
the two always agree: `01` and `10` never happen. Measure qubit 0 and you know qubit 1, and the
other way round.

## 5.3 What makes a state entangled

The state from chapter 2, `H [0,1]`, also has four amplitudes, but it is not entangled: it is
"qubit 0 is `|+⟩` **and** qubit 1 is `|+⟩`". A state like that is a **product state**: you can
describe each qubit separately.

The Bell pair is not a product. Try writing `(|00⟩ + |11⟩)/√2` as
`(a|0⟩ + b|1⟩)(c|0⟩ + d|1⟩)`: you need `ac` and `bd` non-zero but `ad` and `bc` zero, which is
impossible. Neither qubit has a state of its own; only the pair has one. That is what
entangled means.

You can see it in CLIQ by measuring only qubit 0:

[`examples/05-entanglement/bell-measure.cliq`](examples/05-entanglement/bell-measure.cliq):

```cliq
# Measure qubit 0 of a Bell pair: qubit 1 collapses too
H [0]
X [0] [1]
MEASURE [0]
```

```text
$ cliq bell-measure.cliq
cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/3: L4: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |11⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |11⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

Compare with section 4.2, where measuring qubit 0 left qubit 1 alone.

## 5.4 More entanglement

The four **Bell states** are the four ways two qubits can be maximally entangled:

| Name | State | Circuit |
|---|---|---|
| Φ⁺ | `(\|00⟩ + \|11⟩)/√2` | `H [0]`, `X [0] [1]` |
| Φ⁻ | `(\|00⟩ − \|11⟩)/√2` | add `Z [0]` |
| Ψ⁺ | `(\|01⟩ + \|10⟩)/√2` | add `X [1]` |
| Ψ⁻ | `(\|01⟩ − \|10⟩)/√2` | add both |

They come back in chapter 6. With more qubits, CNOTs spread the entanglement further: the
**GHZ state** `(|000...0⟩ + |111...1⟩)/√2` is a Bell pair stretched over many qubits.

## 5.5 SWAP

`SWAP [] [0,1]` trades the states of two qubits. Real hardware often has no SWAP and builds it
from CNOTs. Recall the trick for swapping two numbers without a spare variable:
`a ^= b; b ^= a; a ^= b`. Each `^=` is a CNOT. That is exercise 5.4.

## Exercises

| Exercise | File | Task |
|---|---|---|
| 5.1 | [`5.1-bell.cliq`](exercises/05-entanglement/5.1-bell.cliq) | Make the Bell pair `(\|00⟩ + \|11⟩)/√2`. |
| 5.2 | [`5.2-singlet.cliq`](exercises/05-entanglement/5.2-singlet.cliq) | Make `(\|01⟩ − \|10⟩)/√2`. |
| 5.3 | [`5.3-ghz.cliq`](exercises/05-entanglement/5.3-ghz.cliq) | Make the 4-qubit GHZ state. |
| 5.4 | [`5.4-swap-from-cnots.cliq`](exercises/05-entanglement/5.4-swap-from-cnots.cliq) | Build SWAP from CNOTs only. |
| 5.5 | [`5.5-w-state.cliq`](exercises/05-entanglement/5.5-w-state.cliq) | Challenge: `(\|001⟩ + \|010⟩ + \|100⟩)/√3`. |

5.5 is harder than anything so far. It needs an `Ry` with a carefully chosen angle and a
controlled `Ry`. Use the hints if you get stuck; a W state is worth the effort, since it stays
entangled even after one of its qubits is lost, unlike GHZ.

## Going further: a thousand qubits

A state vector of 1000 qubits would need more numbers than there are atoms in the universe, yet
a GHZ state is easy to describe. Circuits made only of Clifford gates (`H`, `S`, CNOT, `SWAP`,
`X`, `Y`, `Z`, ...) can be simulated by tracking a few Pauli strings instead of all the
amplitudes. CLIQ's **stabilizer backend** does that, so this runs instantly:

```cliq stabilizer
# A 1000-qubit GHZ state
H [0]
for q [range(1, 1000)]:
    X [q-1] [q]
endfor
```

```text
$ cliq ghz1000.cliq --backend stabilizer --expect "Z0 Z999"
<Z0 Z999> = 1
$ cliq ghz1000.cliq --backend stabilizer --expect "Z0"
<Z0> = 0
```

The two far-apart qubits always agree (`⟨Z0 Z999⟩ = 1`), though each alone is random
(`⟨Z0⟩ = 0`). Gates that are not Clifford, such as `T`, are refused by this backend. See the
[Walkthrough, section 17.5](../docs/WALKTHROUGH.md#175-big-circuits---backend-stabilizer-and---backend-mps).

## Summary

* `X [c] [t]` is a CNOT; any gate takes controls, and `X [a,b] [t]` is a Toffoli.
* `H` then CNOT makes a Bell pair: two qubits that always agree, though each alone is random.
* Entangled means the state is not a product of one-qubit states. Measuring one qubit then
  collapses the others.
* SWAP is three CNOTs.
