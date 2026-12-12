# Pick a simulator

**CLIQ: Run with Backend...** asks which simulator to use:

| Backend | Good for |
|---|---|
| State vector | the default, up to 24 qubits |
| Density matrix | exact noise from `NOISE` lines, up to 13 qubits |
| Stabilizer | Clifford circuits (`H`, `S`, CNOT) with thousands of qubits |
| Matrix product state | little entanglement, tens to hundreds of qubits |
| VQE | circuits with `@` angles: finds the lowest energy |

Results print as JSON in the CLIQ terminal. **CLIQ: Show as OpenQASM** opens the circuit in
OpenQASM 3.0 for other tools.
