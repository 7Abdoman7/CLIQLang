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

SWAPs: 1   Gates on 2+ qubits: 3   Depth: 4 -> 5
  line 6: CX q1, q2 needs SWAP 1<->2
Note: exact: no routing from your mapping needs fewer SWAPs with the gates in this order

MAP 0->1, 1->0, 2->2
```

The chip shapes are `line 5`, `ring 6`, `grid 2x3`, `star 5`, `full 4`, your own
`links 0-1, 1-2`, and several IBM chips. `cliq map --chips` lists them.

## 12.2 What a SWAP is

When a gate's two qubits are not neighbours, one of them has to move: a **SWAP** exchanges the
states of two linked qubits. On hardware each SWAP is three CNOTs, so it takes time and adds
noise. A SWAP here only changes where your qubit sits. Unless you ask for noise on SWAPs (12.4),
the state and the counts are exactly what they would be without `CHIP` and `MAP`.

## 12.3 Where you start matters

In a line of three, the middle place has two neighbours and each end has one. Here qubit 0 talks
to both of the others. Put the qubits in order and qubit 0 sits at an end:

```cliq
CHIP line 3
MAP 0->0, 1->1, 2->2
H [0]
X [0] [1]
X [0] [2]
```

`cliq map` shows that the second CNOT needs a SWAP. Now put qubit 0 in the middle, by changing
the second line to `MAP 0->1, 1->0, 2->2`: both gates are between neighbours, and no SWAP is
needed. (The triangle above uses all three pairs, so wherever it starts, it needs one SWAP.)

A good starting place follows two ideas:

* The qubit with the most partners goes where the chip has the most neighbours.
* The gates that come first should need no move at all.

Without a `MAP` line CLIQ suggests one. The suggestion is quick and often good, but not always
the best, and some puzzles below ask you to beat it.

In the [playground](https://cliqlang.org/playground/) you can drag the qubits around the chip:
the `MAP` line is rewritten and the SWAP count follows.

## 12.4 When a SWAP goes wrong

`NOISE SWAP = 0.05` says: after each SWAP the router adds, each of the two chip qubits gets a
random error with a chance of 5%. Now a bad `MAP` does not only cost more, it gives worse
results.

[`examples/12-chips/noisy-swaps.cliq`](examples/12-chips/noisy-swaps.cliq):

```cliq
# A GHZ state on a line, where every SWAP the router adds can go wrong
CHIP line 4
NOISE SWAP = 0.05
H [0]
X [0] [1]
X [0] [2]
X [0] [3]
```

It should measure `0000` or `1111`. Compare two placements exactly, with the density matrix:

```text
$ cliq noisy-swaps.cliq --expect "X0 X1 X2 X3" --density --map "0->0, 1->1, 2->2, 3->3"
<X0 X1 X2 X3> = 0.758834564671
$ cliq noisy-swaps.cliq --expect "X0 X1 X2 X3" --density --map "0->1, 1->0, 2->2, 3->3"
<X0 X1 X2 X3> = 0.871111109257
```

Without noise the value is 1. The first placement needs 2 SWAPs, the second only 1, so less can go
wrong. If one link is worse than the others, say so with `NOISE LINK 1-2 = 0.2` (chip qubit
numbers) and look for a `MAP` that stays off it. `cliq map` shows the rates it uses.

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
* A SWAP moves a qubit on the chip and changes no result by itself. A better `MAP` means fewer of them.
* `NOISE SWAP` and `NOISE LINK` make SWAPs noisy, and then a better `MAP` gives better results.
