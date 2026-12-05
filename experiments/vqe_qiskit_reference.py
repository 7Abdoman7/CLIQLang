import numpy as np
from qiskit_aer.primitives import EstimatorV2 as Estimator
from qiskit import QuantumCircuit
from qiskit.circuit import Parameter
from qiskit.quantum_info import SparsePauliOp
from qiskit_algorithms import VQE
from qiskit_algorithms.optimizers import COBYLA

# -----------------------------
# User choices
# -----------------------------
num_qubits = 1
shots = 1024
max_cobyla_iters = 10

# -----------------------------
# Hamiltonian definition
# H = Z0
# -----------------------------
paulis = ["Z", "X"]
coeffs = [1.0, 0.5]
hamiltonian = SparsePauliOp(paulis, coeffs)

# -----------------------------
# Ansatz choice (custom circuit)
# -----------------------------
from qiskit import QuantumCircuit
from qiskit.circuit import Parameter

def create_ansatz(num_qubits, reps=1):
    """Create a custom ansatz with rotation gates and entanglement"""
    qc = QuantumCircuit(num_qubits)
    
    for rep in range(reps):
        # Rotation layer
        for i in range(num_qubits):
            theta_ry = Parameter(f'θ_ry_{rep}_{i}')
            qc.ry(theta_ry, i)
        
        # Entanglement layer (only if we have more than 1 qubit)
        if num_qubits > 1:
            for i in range(num_qubits - 1):
                qc.cx(i, i + 1)
    
    return qc

ansatz = create_ansatz(num_qubits, reps=1)

# -----------------------------
# Backend + Estimator
# -----------------------------
# Use qiskit_aer.primitives.EstimatorV2
# For EstimatorV2, shots are controlled via run_options
estimator = Estimator(
    options={
        "run_options": {"shots": shots, "seed": 42}
    }
)

# -----------------------------
# Optimizer
# -----------------------------
optimizer = COBYLA(maxiter=max_cobyla_iters)

# -----------------------------
# VQE
# -----------------------------
vqe = VQE(
    estimator=estimator,
    ansatz=ansatz,
    optimizer=optimizer
)

vqe_result = vqe.compute_minimum_eigenvalue(hamiltonian)

print("===== VQE Result =====")
print("Estimated ground energy:", vqe_result.eigenvalue.real)
print("Optimal parameters:", vqe_result.optimal_parameters)

# -----------------------------
# Analytical solution
# -----------------------------
# Exact diagonalization
H_matrix = hamiltonian.to_matrix()
eigvals, eigvecs = np.linalg.eigh(H_matrix)
exact_energy = np.min(eigvals)

print("\n===== Analytical Result =====")
print("Exact ground energy:", exact_energy)

# -----------------------------
# Error
# -----------------------------
error = abs(vqe_result.eigenvalue.real - exact_energy)

print("\n===== Error =====")
print("Absolute error:", error)
