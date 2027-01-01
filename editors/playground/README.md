# CLIQ playground

CLIQ in the browser: the real simulator and parser compiled to WebAssembly (about 430 KB), with a
highlighted editor, live diagnostics from CLIQ's own parser, the state vector, sampled shots and
the OpenQASM export. OpenQASM 2 or 3 runs too: paste it, and the export tab shows it in CLIQ. A circuit with `NOISE` lines (`NOISE FROM ibm_fez` too) gets a Noise tab: ideal against noisy, and what hurts most (up to 14 qubits; wider ones need `cliq noise`, as the report would freeze the page). The IBM chip data is under the Apache 2.0 licence that `build.sh` copies beside the page. Nothing leaves the page.
The circuit is kept in the browser between visits, and **Copy link** puts it, with its seed and shots, in the address
(after the `#`, so no server sees it).
A circuit with a `CHIP` line also shows the chip: drag a qubit (or tap it and then a place; with
the keyboard, arrows and Enter) to another chip qubit, and the `MAP` line is rewritten and the SWAP
count updates. The **Chip** menu writes the `CHIP` line. CLIQ circuits only, not pasted OpenQASM.

**Circuit builder:** click a gate and then a wire, or drag it (mouse, pen or finger); move, duplicate and
delete gates, change angles, define a gate from its matrix, undo and redo. Every change is a small edit of
the text, so comments stay. Keyboard: arrows move, a gate letter or `/` chooses, Enter places or picks up,
Delete removes, Esc cancels. Gates from loops, blocks, macros and oracles are shown locked. CLIQ text only, up to 1024 qubits (a circuit of more than 22 is drawn and mapped, not run). The step slider shows the
state part way through. It is `web/builder.js` with `builder.css`, made for reuse on other pages.

It is live at <https://cliqlang.org/playground/>; to build and serve your own copy:

```bash
rustup target add wasm32-unknown-unknown   # once
./build.sh                                 # writes web/cliq.wasm and web/examples.json
python3 -m http.server -d web 8000         # then open http://localhost:8000
node --test tests/*.test.mjs               # module tests (also compares with the native cliq if built)
```

Limits: up to 22 qubits, up to 100,000 shots, no `@` knobs (VQE needs the command line).
`wasm/` is a small C-ABI wrapper over `cliq::api`; `web/cliq.js` loads it and works in browsers and Node.
