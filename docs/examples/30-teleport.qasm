// Teleport the state ry(1.1)|0> from qubit 0 to qubit 2 (OpenQASM 3.0)
OPENQASM 3.0;
include "stdgates.inc";
qubit[3] q;
bit[2] c;

ry(1.1) q[0];          // the state to send
h q[1];                // a Bell pair between qubits 1 and 2
cx q[1], q[2];
cx q[0], q[1];         // Alice's measurement
h q[0];
c[0] = measure q[0];
c[1] = measure q[1];
if (c[1] == 1) x q[2]; // Bob's corrections
if (c[0] == 1) z q[2];
