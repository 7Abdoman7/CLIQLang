# Write a circuit

Save a file called `bell.cliq` and type `bell`, then press Tab. You get two qubits that always
agree:

```
H [0]
X [0] [1]
MEASURE [0, 1]
```

`H [0]` puts qubit 0 in superposition, `X [0] [1]` flips qubit 1 when qubit 0 is 1 (a CNOT).
Other snippets: `ghz`, `for`, `while`, `if`, `macro`, `noise`, `matrix`, `oracle`, `vqe`.

Hover a gate to read its documentation. Mistakes are underlined as you type.

Rather click than type? `CLIQ: Open Circuit Builder` opens the diagram beside the file: pick a gate and
click a wire, or drag it there, and the text is written for you.
