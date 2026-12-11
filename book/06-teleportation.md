# 6. Teleportation and superdense coding

[Contents](README.md) · Previous: [5. Entanglement](05-entanglement.md) · Next: [7. Oracles](07-oracles.md)

Two classic protocols show what entanglement is good for. In **teleportation**, two classical
bits plus a shared Bell pair move a qubit. In **superdense coding**, one qubit plus a shared
Bell pair moves two classical bits.

## 6.1 Why not just copy the qubit?

Alice has a qubit in some state `a|0⟩ + b|1⟩` and wants Bob to have it. She cannot measure it
and phone him the numbers `a` and `b`: one measurement gives one bit and destroys the rest. She
cannot copy it either: the **no-cloning theorem** says no circuit can turn
`|ψ⟩|0⟩` into `|ψ⟩|ψ⟩` for every `|ψ⟩`. (Try: a CNOT copies `|0⟩` and `|1⟩`, but turns `|+⟩|0⟩`
into a Bell pair, not into `|+⟩|+⟩`.)

## 6.2 The teleportation protocol

Teleportation uses three qubits: Alice's message (qubit 0), Alice's half of a Bell pair
(qubit 1) and Bob's half (qubit 2).

1. **Share a Bell pair** on qubits 1 and 2 (made earlier, before Alice and Bob separate).
2. **Alice** does `X [0] [1]` and `H [0]`, then measures qubits 0 and 1. She sends the two bits
   to Bob by an ordinary channel.
3. **Bob** fixes his qubit: an `X` if qubit 1 read 1, then a `Z` if qubit 0 read 1.

After step 2, the algebra works out to

```text
½ |00⟩ (a|0⟩ + b|1⟩)  +  ½ |01⟩ (a|1⟩ + b|0⟩)  +  ½ |10⟩ (a|0⟩ − b|1⟩)  +  ½ |11⟩ (a|1⟩ − b|0⟩)
```

where the first two digits are Alice's qubits and the last part is Bob's qubit. Whatever Alice
reads, Bob's qubit is the message with an `X`, a `Z`, both or neither applied, and Alice's two
bits tell him which. After his fix, Bob holds `a|0⟩ + b|1⟩`.

Notice what did **not** happen: no gate ever touched qubit 0 and qubit 2 together, and Alice's
qubit was destroyed by her measurement, so there is still only one copy. Nothing travels faster
than light either: Bob's qubit is useless until the two bits arrive.

The [Walkthrough, section 16.1](../docs/WALKTHROUGH.md#161-project-quantum-teleportation)
steps through a finished teleportation circuit. In exercise 6.1 you write it yourself. The
checker prepares five different messages on qubit 0 (including ones with complex phases),
runs your circuit 200 times for each, and checks that qubit 2 always ends as the message. It
also refuses any gate that touches both qubit 0 and qubit 2, and SWAP.

## 6.3 Superdense coding

Now the other way round. Alice and Bob share a Bell pair `(|00⟩ + |11⟩)/√2`: qubit 0 is
Alice's, qubit 1 is Bob's. Alice wants to send two bits. She applies one gate to her qubit
only:

| Bits | Alice applies | The pair becomes |
|---|---|---|
| 00 | `I` (nothing) | `(\|00⟩ + \|11⟩)/√2` |
| 01 | `X` | `(\|10⟩ + \|01⟩)/√2` |
| 10 | `Z` | `(\|00⟩ − \|11⟩)/√2` |
| 11 | `Y` (an `X` and a `Z`) | `(\|10⟩ − \|01⟩)/√2`, up to a phase |

She sends her one qubit to Bob. He now holds both, in one of the four Bell states, and these
four states can be told apart perfectly. Your job in exercise 6.2 is Bob's: turn each Bell
state back into the plain two bits. Hint: the Bell pair was made by `H` then a CNOT. What
undoes that?

[`examples/06-teleportation/dense-try.cliq`](examples/06-teleportation/dense-try.cliq):

```cliq
# Superdense coding, Alice's half: she sends the bits 10
H [0]
X [0] [1]
Z [0]
```

```text
$ cliq dense-try.cliq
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
--> Applying Step 3/3: L4: Z C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : -0.7071 (P = 0.500000)
Final State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : -0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

## Exercises

| Exercise | File | Task |
|---|---|---|
| 6.1 | [`6.1-teleport.cliq`](exercises/06-teleportation/6.1-teleport.cliq) | Teleport qubit 0 onto qubit 2. |
| 6.2 | [`6.2-superdense.cliq`](exercises/06-teleportation/6.2-superdense.cliq) | Decode Alice's two bits from the pair. |

In 6.2 the line marked `# <- cliq check swaps this line` is Alice's encoding. The checker
replaces it with `I`, `X`, `Z` and `Y` in turn. While you work, change it yourself to try each
one, and keep the marker comment on it.

## Summary

* Quantum states cannot be copied (no-cloning).
* Teleportation: Bell pair + Alice's `CNOT`, `H`, two measurements + Bob's conditional `X` and
  `Z` move a qubit using two classical bits.
* Superdense coding: Bell pair + one of `I`, `X`, `Z`, `Y` on Alice's qubit sends two bits in
  one qubit. Bob decodes with `CNOT` then `H`.
