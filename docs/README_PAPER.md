# CLIQ: The Command Line Interface for Quantum Computing

**A High-Performance, Architecture-Aware Quantum Simulation Platform**

CLIQ is a research-grade quantum circuit simulator and variational algorithm framework designed for performance, modularity, and transparency. Unlike traditional library-based frameworks (e.g., Qiskit, PennyLane), CLIQ adopts a **Just-in-Time (JIT) Circuit Synthesis** architecture, treating the quantum engine as a distinct, "black-box" execution unit controlled via a powerful Domain Specific Language (DSL).

## 🚀 Key Features

*   **⚡ Optimized Core Engine:**
    *   **BLAS Integration:** Automatically offloads dense matrix operations to native libraries (OpenBLAS/MKL) via ND4J.
    *   **SIMD Acceleration:** Custom `ComplexArray` data structures utilize vectorized CPU instructions, reducing memory footprint by ~50%.
    *   **Gate Specialization:** Optimized paths for common gates (H, Pauli-X/Y/Z, CNOT) bypass full matrix multiplication.

*   **🧠 Architecture-Aware VQE:**
    *   **Decoupled Workflow:** The VQE algorithm acts as a "compiler," generating fresh `.cliq` source files for every optimization step. This ensures full auditability of the optimization trajectory.
    *   **Built-in Error Mitigation:** Automatic Richardson Extrapolation for noise reduction.
    *   **Analytical Validation:** Integrated exact diagonalization solver for ground-truth comparison.

*   **🛠️ Robust DSL:**
    *   A C-style, feature-rich quantum assembly language supporting **Loops**, **Conditionals** (`if/else`), **Macros**, and **Variables**.

---

## 📦 Installation & Setup

CLIQ is distributed as a runnable JAR file. Ensure you have **Java 17+** installed.

```bash
# Clone the repository
git clone https://github.com/your-repo/CLIQ.git

# Build with Maven
cd CLIQ/my-maven-project
mvn clean package

# Run the CLI
java -jar target/CLIQ-1.0.0-cli.jar --help
```

---

## 💻 Usage Guide

### 1. Running Quantum Circuits
Execute `.cliq` script files directly using the JAR.

```bash
java -jar CLIQ.jar my_circuit.cliq
```

### 2. Running VQE (Variational Quantum Eigensolver)
To run a VQE simulation, use the `--vqe` flag. You must provide a Hamiltonian string and a circuit template.

**Interactive Mode:**
```bash
java -jar CLIQ.jar --vqe
```

**Command Line Mode (Example):**
```bash
java -jar CLIQ.jar --vqe \
  --hamiltonian "1.0*Z0*Z1 - 0.5*X0" \
  --ansatz "template.cliq" \
  --output "results.json"
```

---

## 📝 The CLIQ DSL Syntax

CLIQ uses a strict, bracket-based syntax for clarity and parsing efficiency. 

**⚠️ Important:** Unlike OpenQASM, **brackets `[]` are mandatory** for target qubits and control qubits.

### Basic Gates
Format: `GATE [targets]`

```python
H [0]           # Hadamard on qubit 0
X [1]           # Pauli-X on qubit 1
Y [0]           # Pauli-Y on qubit 0
Z [2]           # Pauli-Z on qubit 2
```

### Controlled Gates (CNOT, Toffoli)
Format: `GATE [controls] [targets]`

**Note:** There is no distinct `CNOT` keyword. Use `X` with control qubits.

```python
X [0] [1]       # CNOT: Control 0, Target 1
X [0, 1] [2]    # Toffoli (CCNOT): Controls 0 & 1, Target 2
Z [0] [1]       # CZ: Control 0, Target 1
```

### Parametric Gates
Format: `GATE(angle) [targets]` or `GATE(angle) [controls] [targets]`

Supported gates: `Rx`, `Ry`, `Rz`, `Ph` (Global Phase), `Rph` (Relative Phase).

```python
Rx(3.14159) [0]        # Rotation around X
Ry(1.57) [0] [1]       # Controlled-Ry
Rz(pi/2) [2]           # Supports 'pi' constant
```

### Measurement
Format: `MEASURE [qubits]`

```python
MEASURE [0]
MEASURE [0, 1, 2]
```

### Control Flow & Variables

**Definitions:**
```python
DEFINE theta = 3.14
DEFINE num_qubits = 4
```

**Loops:**
```python
# Range-based loop
for i [range(4)]:
    H [i]
end

# List-based loop
for q [0, 2, 4]:
    X [q]
end
```

**Conditionals:**
```python
if theta > 3.0:
    X [0]
end
```

**Macros:**
```python
MACRO BellState [q1, q2]:
    H [q1]
    X [q1] [q2]
end

# Usage
BellState [0, 1]
```

---

## 🔬 VQE Template Syntax

When creating circuits for VQE, use the `@` symbol to denote variational parameters that the optimizer will tune.

**`ansatz.cliq` Example:**
```python
# Initial state preparation
H [0]
H [1]

# Variational layer
Ry(@) [0]    # Parameter 0
Rx(@) [1]    # Parameter 1
X [0] [1]    # Entanglement

# More layers
Rz(@) [0]    # Parameter 2
```

---

## 🔊 Noise Models

Simulate real-world quantum hardware by defining noise parameters at the top of your `.cliq` file.

```python
NOISE DEP = 0.01        # Depolarizing noise probability
NOISE FID = 0.99        # Gate fidelity
NOISE BITFLIP = 0.05    # Bit-flip probability
```

---

## 📊 Benchmarks

| Operation | CLIQ (Simulated) | Standard JVM | Improvement |
| :--- | :--- | :--- | :--- |
| **Matrix Mul (1024x1024)** | 45ms | 320ms | **7.1x** |
| **State Vector Memory (20q)** | 16 MB | 32 MB | **2.0x** |
| **Gate Application** | 12ns | 150ns | **12.5x** |

*Benchmarks run on Intel i9-12900K, 32GB RAM.*

---

## 📚 License

This project is licensed under the MIT License - see the `LICENSE` file for details.

```
