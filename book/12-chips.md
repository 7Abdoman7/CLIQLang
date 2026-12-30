# 12. Chips and SWAPs

[Contents](README.md) · Previous: [11. VQE](11-vqe.md)

So far any qubit could talk to any other. On real hardware a qubit talks only to its
neighbours. This chapter is about what that costs, and how to pay less.

## 12.1 A chip is a map of neighbours

A **chip** has qubits of its own, some of them joined by **links**. A two-qubit gate works only
across a link. Tell CLIQ which chip you mean with a `CHIP` line, and which chip qubit each of
your qubits sits on with a `MAP` line.

[`examples/12-chips/triangle.cliq`](examples/12-chips/triangle.cliq):

```cliq
# Three qubits that all talk to each other, on a line
CHIP line 3
MAP 0->1, 1->0, 2->2
H [0]
X [0] [1]
X [1] [2]
X [0] [2]
```

`MAP 0->1` reads "circuit qubit 0 sits on chip qubit 1". `cliq map` shows the result:

```text
$ cliq map triangle.cliq
Chip: line 3 (3 qubits, 2 links)
Mapping (yours): q0 on 1, q1 on 0, q2 on 2

  0:q1──1:q0──2:q2

SWAPs: 2   Gates on 2+ qubits: 3   Depth: 4 -> 6
  line 6: CX q1, q2 needs SWAP 0<->1
  line 7: CX q0, q2 needs SWAP 0<->1

MAP 0->1, 1->0, 2->2
```

The chip shapes are `line 5`, `ring 6`, `grid 2x3`, `star 5`, `full 4`, your own
`links 0-1, 1-2`, and several IBM chips. `cliq map --chips` lists them.

## 12.2 What a SWAP is

When a gate's two qubits are not neighbours, one of them has to move: a **SWAP** exchanges the
states of two linked qubits. On hardware each SWAP is three CNOTs, so it takes time and adds
noise. A SWAP here only changes where your qubit sits. The state and the counts are exactly
what they would be without `CHIP` and `MAP`.

## 12.3 Where you start matters

In a line of three, two pairs are neighbours and one pair is not. The triangle circuit uses all
three pairs, so at least one SWAP is needed. Put the qubits in order instead:

```cliq
CHIP line 3
MAP 0->0, 1->1, 2->2
H [0]
X [0] [1]
X [1] [2]
X [0] [2]
```

Now only the last gate needs a SWAP. A good starting place follows two ideas:

* The qubit with the most partners goes where the chip has the most neighbours.
* The gates that come first should need no move at all.

Without a `MAP` line CLIQ suggests one. The suggestion is quick and often good, but not always
the best, and some puzzles below ask you to beat it.

In the [playground](https://cliqlang.org/playground/) you can drag the qubits around the chip:
the `MAP` line is rewritten and the SWAP count follows.

## Exercises

In each file, change **only the `MAP` line** until the circuit needs as few SWAPs as possible.
Your `MAP` line must
name every qubit: leaving some to CLIQ does not count. `cliq check` also fails a circuit whose
gates or `CHIP` line changed.

| Exercise | File | Task |
|---|---|---|
| 12.1 | [`12.1-star-on-a-line.cliq`](exercises/12-chips/12.1-star-on-a-line.cliq) | One qubit talks to three, on a line: 1 SWAP. |
| 12.2 | [`12.2-ring-on-a-grid.cliq`](exercises/12-chips/12.2-ring-on-a-grid.cliq) | Six qubits on a 2x3 grid: no SWAP at all. |
| 12.3 | [`12.3-five-in-a-row.cliq`](exercises/12-chips/12.3-five-in-a-row.cliq) | Five qubits on a line: 2 SWAPs. |
| 12.4 | [`12.4-t-shaped-chip.cliq`](exercises/12-chips/12.4-t-shaped-chip.cliq) | A T-shaped chip: 1 SWAP. |

## Summary

* A chip is qubits and links; a two-qubit gate needs a link.
* `CHIP` names the chip, `MAP` places your qubits, `cliq map` counts the SWAPs.
* A SWAP moves a qubit on the chip and changes no result. A better `MAP` means fewer of them.
