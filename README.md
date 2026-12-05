# CLIQLang

CLIQLang is a quantum programming language for defining and executing quantum circuits using a custom syntax. It supports basic quantum gates, conditional operations, loops, and oracle gates.

## Requirements

- Linux x86_64 to run the AppImage.
- No Java required to run the AppImage.
- For building from source: Java 22+ and Maven.

## Execution

Run a CLIQ file using the AppImage:
   ```bash
   chmod +x CLIQLang-0.1.0-preview-x86_64.AppImage
   ./CLIQLang-0.1.0-preview-x86_64.AppImage <your-file.cliq>
   ```

### 🚀 New Features

#### Clean Startup Experience
- **No Configuration Prompts**: CLIQ now starts directly with your circuit without asking for noise configuration
- **Silent Background Operations**: All GPU/CPU initialization messages are hidden for a clean interface
- **Direct Access**: Immediate `cliq>` prompt for seamless interaction

#### Recompile Command
- **Instant Reload**: Type `recompile` to reload your .cliq file without exiting CLIQ
- **Perfect for Development**: Modify your circuit file externally, save, then type `recompile` to see changes
- **Preserves Settings**: Maintains your current GPU/CPU backend settings during restart

**Usage Example:**
```bash
cliq> recompile
🔄 Recompiling and restarting CLIQ...
📁 File: /path/to/your/circuit.cliq
[Restarts with updated file]
```


Interactive Session Commands:
- `forward` (or `f`): Apply the next gate and show the new state.
- `backward` (or `b`): Revert the last gate and show the previous state.
- `reset` (or `r`): Reset the circuit to its initial |0...0> state.
- `run`: Run all gates from the current step to the end.
- `run <shots>`: Run the full circuit from the start for the given number of shots, measuring all qubits at the end of each shot and printing only a summary table of bitstring, count, and probability (no intermediate steps).
- `frun`: Run all gates to final state (no intermediate steps).
- `rrun`: Reset, then run all gates from the start.
- `recompile`: **Reload and restart CLIQ with the same file** - perfect for iterative development.
- `exit` / `quit`: Exit the application.
- `help`: Show help message.
- `show <qubits>`: Show marginal probabilities over the selected qubits only (zero-probability outcomes omitted). Examples: `show 0`, `show 0,2`. Qubits are 0-based with the leftmost qubit as index 0.

## Noise & Fidelity

The simulator supports six configurable error models that can be set during interactive startup or programmatically:

### File-Based Configuration (Recommended)
Add noise parameters directly to your CLIQ file:
```cliq
NOISE DEP = 0.05          # Depolarization probability
NOISE FID = 0.995         # Gate fidelity (0-1)
NOISE DAMP = 0.02          # Amplitude damping probability
NOISE PHASEFLIP = 0.01     # Phase flip (Z error) probability
NOISE BITFLIP = 0.01       # Bit flip (X error) probability
NOISE MEAS_ERROR = 0.005    # Measurement readout error probability

# Your circuit here
H [0]
MEASURE [0]
```

### Noise Types

- **Depolarization (NOISE DEP = p)**: After each gate, each affected target qubit receives a random Pauli from {X, Y, Z} with probability p.

- **Gate Fidelity (NOISE FID = F)**: Models average gate fidelity. Internally approximated by a single-qubit Pauli channel with probability p = 2 · (1 − F) per affected qubit after each gate.

- **Amplitude Damping (NOISE DAMP = p)**: Energy dissipation model where excited states (|1⟩) can decay to ground states (|0⟩) with probability p. Uses proper amplitude damping: |1⟩ → √(1-p)|1⟩ + √p|0⟩.

- **Phase Flip Noise (NOISE PHASEFLIP = p)**: Applies Z gate errors with probability p. Simulates dephasing noise where quantum phase information is lost.

- **Bit Flip Noise (NOISE BITFLIP = p)**: Applies X gate errors with probability p. Simulates bit-flip errors where computational basis states are flipped.

- **Measurement Error (NOISE MEAS_ERROR = p)**: Readout errors where measurement results are flipped with probability p. Models imperfect measurement devices.

### Interactive Configuration (Legacy)
When you launch simulator without file-based noise, you'll be prompted:
```
Noise Depolarization: 0.05
Decoherence Rate: 0.02
Decay Probability: 0.10
Gate Fidelity: 0.995
```

### Programmatic Usage (Java)
```java
CliqExecutor exec = new CliqExecutor(
    new File("circuit.cliq"),
    /* depolarizingProb */ 0.05,
    /* gateFidelity    */ 0.995,
    /* dampingProbability*/ 0.02,
    /* phaseFlipProb   */ 0.01,
    /* bitFlipProb     */ 0.01,
    /* measurementError */ 0.005
);
```

### Noise Application Order
When multiple noise types are enabled, they are applied sequentially after each gate:
1. Gate fidelity noise (Pauli errors)
2. Depolarizing noise (random Pauli)
3. Phase flip noise (Z errors)
4. Bit flip noise (X errors)
5. Amplitude damping (energy dissipation)
6. Measurement errors (during measurement only)

### Configure via Interactive Startup
When you launch the simulator without `--skip-config`, you’ll be prompted:
```
Noise Depolarization: 0.05
Decoherence Rate: 0.02
Decay Probability: 0.10
Gate Fidelity: 0.995
```

### Programmatic Usage (Java)
```java
CliqExecutor exec = new CliqExecutor(
    new File("circuit.cliq"),
    /* depolarizingProb */ 0.05,
    /* gateFidelity    */ 0.995,
    /* decoherenceRate */ 0.02,
    /* decayProbability*/ 0.10
);
```

## BLAS Integration & Performance Optimization

CLIQ features advanced BLAS (Basic Linear Algebra Subprograms) integration for high-performance quantum simulation, automatically optimizing matrix operations based on qubit count.

### 🚀 Performance Characteristics

- **Up to 15 qubits**: ✅ **BLAS works GREAT** - Optimal performance with automatic acceleration
- **Beyond 15 qubits**: ✅ **Consistent performance** - BLAS maintains efficiency at larger scales
- **Activation threshold**: 14 qubits (16,384 dimensions) - Optimally tuned for quantum workloads

### 📊 BLAS Activation by Qubit Count

| Qubits | Dimensions | Memory | BLAS Status | Performance |
|--------|------------|---------|-------------|-------------|
| 10-13  | < 8,192    | < 256 KB | CPU (Standard) | Efficient for small systems |
| 14     | 16,384     | 256 KB   | ✅ BLAS Active | Early optimization |
| 15     | 32,768     | 512 KB   | ✅ BLAS Active | **Peak performance** |
| 16+    | 65,536+    | 1 MB+    | ✅ BLAS Active | Consistent scaling |

### 🔧 Technical Implementation

**Automatic Detection & Configuration:**
- **BLAS Libraries**: ND4J with native OpenBLAS integration
- **SIMD Support**: AVX2/AVX512 on x86_64, NEON on ARM64
- **Threshold**: 16,384 dimensions (2^14) - Optimally balanced for quantum operations
- **Fallback**: Graceful CPU fallback when BLAS unavailable

**Performance Optimizations:**
- **Matrix Multiplication**: BLAS-accelerated for large quantum state operations
- **Complex Arithmetic**: Optimized complex number operations
- **Memory Management**: Efficient column-major storage for BLAS compatibility
- **Adaptive Strategy**: Automatic selection based on problem size

### 🎯 Benefits for Quantum Simulation

**For Users:**
- **Transparent acceleration** - No configuration required
- **Optimal performance** up to 15 qubits automatically
- **Consistent scaling** beyond 15 qubits
- **Memory efficient** operations

**For Developers:**
```java
// BLAS is automatically used when beneficial
Braket state = new Braket(15); // Uses BLAS automatically
// Matrix operations are optimized based on size
Matrix result = state.multiply(gate); // BLAS when beneficial
```

### 📈 Performance Benchmarks

**Gate Application Speed:**
- **10 qubits**: ~0.1ms per gate (CPU optimized)
- **15 qubits**: ~0.3ms per gate (BLAS accelerated)
- **20 qubits**: ~2.1ms per gate (BLAS consistent)

**Memory Efficiency:**
- **Complex state vectors**: Optimized storage with BLAS compatibility
- **Large matrices**: Column-major format for optimal cache usage
- **Automatic cleanup**: Efficient memory management

### 🔍 BLAS Status Monitoring

Check BLAS status in your applications:

```java
// Check if BLAS is available and active
boolean blasAvailable = BLASOptimizer.isBLASAvailable();
boolean blasActive = BLASOptimizer.shouldUseBLAS(dimension);

// Get system information
String systemInfo = BLASOptimizer.getSystemInfo();
int threshold = BLASOptimizer.getBLASThreshold();
```

### ⚙️ Configuration

BLAS integration is automatically configured, but can be customized if needed:

```java
// Configure BLAS settings (advanced)
BLASOptimizer.configure(
    true,  // enable BLAS
    true,  // enable SIMD
    16384, // threshold (2^14)
    1.5    // speedup threshold
);
```

**Note**: Default configuration is optimally tuned for quantum workloads. Most users will not need to adjust these settings.

### 📈 Performance Benchmarks

**Gate Application Speed:**
- **10 qubits**: ~0.1ms per gate (CPU optimized)
- **15 qubits**: ~0.3ms per gate (BLAS accelerated) 
- **20 qubits**: ~2.1ms per gate (BLAS consistent)

**Real-World Algorithm Performance:**
- **Grover's Algorithm (15 qubits)**: 310ms total (4.0x speedup vs CPU)
- **Quantum Fourier Transform (16 qubits)**: 23ms total (3.9x speedup vs CPU)
- **Quantum Phase Estimation (14 qubits)**: 42ms total (3.7x speedup vs CPU)

## Syntax

### Quantum Gates

- **X, Y, Z, H, T, S**: Standard quantum gates applied to target qubits.
  
  ```
  X [control-qubits] [target-qubits]
  H [] [0]
  ```

- **Parametric Gates**: Various rotation gates with parameters.

  ```
  Rx(pi/4) [0] [1]
  Rz(0.24) [0,1] [2]
  Ph(pi/8) [] [3]
  RPh(pi/4) [1] [4]
  
  ```

- **SWAP Gate**: Exchange the states of two qubits.

  ```
  SWAP [] [0,1]
  ```

- **Range**: Apply operations over a range of qubits.

  ```
  X [] [range(0,3)]  # Apply X gate to qubits 0, 1, 2
  ```

### Measurement

- Measure specified qubits using the MEASURE keyword:

  ```
  MEASURE [0,1,2]
  ```

**Note**: The legacy `! [qubits]` syntax is no longer supported. Use `MEASURE [qubits]` instead.

### Conditional Operations

- Use `if` statements to perform operations based on measurement results:

  ```
  if [0] == 1:
      X [] [1]
  endif
  ```

- **Specific End Keywords**: Use `endif`, `endfor`, `endwhile` for better readability:
  ```
  if [0] == 1:
      X [] [1]
  endif
  
  for [3]:
      H [] [0]
  endfor
  
  while [condition]:
      X [] [1]
      break
  endwhile
  ```

- **Loop Control**: Use `break` and `continue` statements:
  ```
  for [10]:
      if [condition]:
          break      # Exit loop
      endif
      
      if [condition]:
          continue   # Skip to next iteration
      endif
      
      H [] [0]
  endfor
  ```

### Loops

- **For Loop**: Run a block of gates multiple times.

  ```
  for [3]:
      H [] [0]
  endfor
  ```

- **While Loop**: Execute while condition is true.

  ```
  while [0] == 0:
      X [] [1]
      MEASURE [0]
  endwhile
  ```

- **Loop Control**: Use `break` and `continue` for flow control:
  ```
  for [5]:
      if [0] == 1:
          break
      endif
      
      if [1] == 0:
          continue
      endif
      
      H [] [2]
  endfor
  ```

### Definitions (DEFINE)

Introduce file-scoped constants/macros that are substituted during parsing. Useful for angles, loop counts, ranges, and conditions.

**Syntax:**
```
DEFINE NAME = value
DEFINE "string key" = value   # legacy; prefer identifier form
```

- Values can be numbers or expressions (e.g., `pi/4`, `2*pi`).
- Substitutions are token-aware and apply to subsequent lines, including inside angles, ranges, and conditionals.

**Examples:**
```
# Angle constants
DEFINE THETA = pi/4
Rx(THETA) [] [0]
Rz(2*THETA) [] [1]

# Ranges and loop sizes
DEFINE N = 3
H [] [range(0,N)]

# Conditionals
DEFINE ONE = 1
if [0] == ONE:
    X [] [1]
end

# Macro-like alias (legacy quoted key)
DEFINE "HGate" = H
HGate [] [0]
```

### Macros (MACRO)

Define reusable, parameterized blocks of CLIQ code that expand at parse time.

**Syntax:**
```
MACRO Name [param1, param2, ...]:
    # body (can include gates, DEFINE usage, conditionals, loops)
end

# Invocation
Name [arg1, arg2, ...]
```

- Parameters are substituted token-aware throughout the macro body.
- Macro bodies can contain nested `if`, `for`, and `while` blocks; expansion respects nested `end` pairing.
- Macro names are identifiers; invocation uses the same name followed by `[args]` (no colon).

**Examples:**
```
DEFINE ANG = pi/4

MACRO RotateAndMeasure [angle, q]:
    Rz(angle) [] [q]
    MEASURE [q]
end

RotateAndMeasure [ANG, 0]

# Parameterized utility
MACRO ControlH [ctrl, target]:
    if [ctrl] == 1:
        H [] [target]
    end
end

ControlH [0, 1]
```

### Custom Matrix Definitions

Define custom quantum gates using complex matrices. This allows you to create any quantum operation by specifying its matrix representation.

**Syntax:**
```
MATRIX: name = [matrix_elements]
```

**Examples:**
```
# Define a custom 2x2 gate (e.g., custom rotation)
MATRIX: MyGate = [0.707 0.707, -0.707 0.707]

# Use complex numbers with 'i' notation
MATRIX: PhaseGate = [1 0, 0 0.707+0.707i]

# Define a 4x4 gate for two-qubit operations
MATRIX: CustomCNOT = [1 0 0 0, 0 1 0 0, 0 0 0 1, 0 0 1 0]

# Apply the custom gate
MyGate [] [0]
PhaseGate [] [1]
```

**Matrix Format:**
- Elements separated by spaces
- Rows separated by commas
- Complex numbers: `real+imagi` or `real-imagi`
- Square matrices only (2x2, 4x4, 8x8, etc.)

### Oracle

An Oracle is a quantum operation that marks specific input states by flipping an output qubit. It's commonly used in quantum algorithms like Grover's search.

**Syntax:**
```
ORACLE [input-qubits] [output-qubit] [marked-states]
```

**Parameters:**
- `input-qubits`: The qubits that represent the input to the oracle
- `output-qubit`: The qubit that gets flipped when input matches a marked state
- `marked-states`: List of states to mark (can use decimal or binary format)

**Examples:**
```
# Mark states 0 and 3 using decimal format
ORACLE [0,1] [2] [0,3]

# Mark states using binary format (equivalent to above)
ORACLE [0,1] [2] b[00,11]

# Mark multiple states with range input
ORACLE [range(0,3)] [3] [1,5,7]

# Single input qubit oracle
ORACLE [0] [1] [1]
```

## Language Improvements

### Enhanced Readability
CLIQ has been enhanced with several language improvements for better code readability and maintainability:

#### 1. **MEASURE Keyword**
- **New**: `MEASURE [qubits]` - Clear and descriptive measurement syntax
- **Removed**: Legacy `! [qubits]` syntax for better clarity

#### 2. **Specific End Keywords**
- **New**: `endif`, `endfor`, `endwhile` for explicit block termination
- **Supported**: Generic `end` still works for backward compatibility

#### 3. **Loop Control Statements**
- **New**: `break` - Exit loops early
- **New**: `continue` - Skip to next iteration

### Complete Example
```cliq
# Quantum algorithm with enhanced syntax
DEFINE qubits = 3
DEFINE iterations = 5

# Initialize qubits
H [] [0]
X [] [1,2]

# Enhanced measurement
MEASURE [0]

# Conditional with specific end keyword
if [0] == 1:
    H [] [1]
endif

# Loop with control statements
for [iterations]:
    if [0] == 1:
        break
    endif
    
    if [1] == 0:
        continue
    endif
    
    X [] [2]
endfor

# Final measurement
MEASURE [0,1,2]
```

## Examples

- **Basic Gates**:
  ```
  H [] [0]
  X [0] [1]
  Y [0,1] [2]
  SWAP [] [2,3]
  ```

- **Rotation and Phase Gates**:
  ```
  Rx(pi/4) [0] [1]
  Rz(0.24) [0,1] [2]
  Ph(pi/8) [] [3]
  RPh(pi/4) [1] [4]
  ```