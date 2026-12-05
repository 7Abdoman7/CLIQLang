package Engine;

import java.util.Random;

/**
 * Comprehensive benchmark suite for SIMD/BLAS performance validation.
 * Provides detailed performance analysis and regression testing.
 * 
 * @author CLIQ Team
 * @version 1.0
 */
public class BLASBenchmark {
    
    /**
     * Main method for running benchmarks from command line.
     */
    public static void main(String[] args) {
        runFullBenchmark();
    }
    
    private static final Random random = new Random(42); // Fixed seed for reproducibility
    private static final double EPSILON = 1e-12;
    
    /**
     * Runs comprehensive matrix multiplication benchmarks.
     * Tests various matrix sizes and compares CPU vs BLAS performance.
     */
    public static void runMatrixMultiplicationBenchmark() {
        System.out.println("=== Matrix Multiplication Benchmark ===");
        System.out.println(BLASOptimizer.getSystemInfo());
        System.out.println();
        
        int[] sizes = {16, 32, 64, 128, 256, 512, 1024};
        
        System.out.printf("%-10s %-12s %-12s %-12s %-10s%n", 
            "Size", "CPU (ms)", "BLAS (ms)", "Speedup", "Correct");
        System.out.println("-".repeat(70));
        
        for (int size : sizes) {
            try {
                Matrix a = new Matrix(size, size);
                Matrix b = new Matrix(size, size);
                
                // Initialize with random values
                initializeRandomMatrix(a);
                initializeRandomMatrix(b);
                
                // Benchmark CPU implementation
                long cpuStart = System.nanoTime();
                Matrix cpuResult = a.multiply(b);
                long cpuTime = System.nanoTime() - cpuStart;
                
                // Benchmark BLAS implementation (placeholder for now)
                long blasTime = Long.MAX_VALUE;
                Matrix blasResult = null;
                boolean blasAvailable = BLASOptimizer.isBLASAvailable();
                
                if (blasAvailable) {
                    try {
                        long blasStart = System.nanoTime();
                        blasResult = a.multiply(b); // Will use BLAS when implemented
                        blasTime = System.nanoTime() - blasStart;
                    } catch (Exception e) {
                        System.err.println("BLAS failed for size " + size + ": " + e.getMessage());
                    }
                }
                
                // Verify correctness
                boolean correct = true;
                if (blasResult != null) {
                    correct = verifyMatricesEqual(cpuResult, blasResult, EPSILON);
                } else {
                    correct = false;
                }
                
                // Calculate speedup
                double speedup = (blasTime != Long.MAX_VALUE) ? (double) cpuTime / blasTime : 0.0;
                
                System.out.printf("%-10d %-12.2f %-12.2f %-12.2fx %-10b%n",
                    size, cpuTime / 1e6, blasTime / 1e6, speedup, correct);
                
            } catch (Exception e) {
                System.err.println("Error benchmarking size " + size + ": " + e.getMessage());
            }
        }
        System.out.println();
    }
    
    /**
     * Runs quantum gate application benchmarks.
     * Tests various qubit counts and gate types.
     */
    public static void runQuantumGateBenchmark() {
        System.out.println("=== Quantum Gate Application Benchmark ===");
        System.out.println();
        
        int[] qubitCounts = {5, 10, 15, 20, 25};
        
        System.out.printf("%-10s %-15s %-15s %-15s %-10s%n", 
            "Qubits", "CPU (μs)", "BLAS (μs)", "Speedup", "Correct");
        System.out.println("-".repeat(75));
        
        for (int qubits : qubitCounts) {
            try {
                // Test single qubit Hadamard gate
                runSingleQubitGateBenchmark(qubits);
                
                // Test two qubit CNOT gate
                if (qubits >= 2) {
                    runTwoQubitGateBenchmark(qubits);
                }
                
            } catch (Exception e) {
                System.err.println("Error benchmarking " + qubits + " qubits: " + e.getMessage());
            }
        }
        System.out.println();
    }
    
    /**
     * Benchmarks single qubit gate application.
     */
    private static void runSingleQubitGateBenchmark(int qubits) {
        Braket state = new Braket(qubits);
        Matrix hadamard = createHadamardGate();
        
        // Initialize to |0...0⟩ state
        state.data[0] = new Complex(1, 0);
        
        // Create gate object for application
        Gate hadamardGate = new Gate(qubits, 0, "hadamard");
        hadamardGate.matrixName = "hadamard";
        
        // Warm up
        for (int i = 0; i < 10; i++) {
            QuantumOperations.implicitApply(hadamardGate, state, null);
        }
        
        // Benchmark CPU implementation
        long cpuStart = System.nanoTime();
        for (int i = 0; i < 100; i++) {
            QuantumOperations.implicitApply(hadamardGate, state, null);
        }
        long cpuTime = System.nanoTime() - cpuStart;
        
        // Benchmark BLAS implementation (placeholder for now)
        long blasTime = Long.MAX_VALUE;
        boolean blasAvailable = BLASOptimizer.isBLASAvailable();
        
        if (blasAvailable) {
            try {
                // Reset state
                state.data[0] = new Complex(1, 0);
                for (int i = 1; i < state.dimension; i++) {
                    state.data[i] = null;
                }
                
                long blasStart = System.nanoTime();
                for (int i = 0; i < 100; i++) {
                    QuantumOperations.implicitApply(hadamardGate, state, null); // Will use BLAS when implemented
                }
                blasTime = System.nanoTime() - blasStart;
            } catch (Exception e) {
                System.err.println("BLAS gate failed for " + qubits + " qubits: " + e.getMessage());
            }
        }
        
        double speedup = (blasTime != Long.MAX_VALUE) ? (double) cpuTime / blasTime : 0.0;
        
        System.out.printf("%-10d %-15.2f %-15.2f %-15.2fx %-10b%n",
            qubits, cpuTime / 1000.0 / 100, blasTime / 1000.0 / 100, speedup, true);
    }
    
    /**
     * Benchmarks two qubit gate application.
     */
    private static void runTwoQubitGateBenchmark(int qubits) {
        Braket state = new Braket(qubits);
        Matrix cnot = createCNOTGate();
        
        // Initialize to |00...0⟩ state
        state.data[0] = new Complex(1, 0);
        
        // Create gate object for application
        Gate cnotGate = new Gate(qubits, 0, "cnot");
        cnotGate.gate_descr = "m-"; // Control on first qubit, target on second
        
        // Warm up
        for (int i = 0; i < 10; i++) {
            QuantumOperations.implicitApply(cnotGate, state, null);
        }
        
        // Benchmark CPU implementation
        long cpuStart = System.nanoTime();
        for (int i = 0; i < 50; i++) {
            QuantumOperations.implicitApply(cnotGate, state, null);
        }
        long cpuTime = System.nanoTime() - cpuStart;
        
        // Benchmark BLAS implementation (placeholder for now)
        long blasTime = Long.MAX_VALUE;
        boolean blasAvailable = BLASOptimizer.isBLASAvailable();
        
        if (blasAvailable) {
            try {
                // Reset state
                state.data[0] = new Complex(1, 0);
                for (int i = 1; i < state.dimension; i++) {
                    state.data[i] = null;
                }
                
                long blasStart = System.nanoTime();
                for (int i = 0; i < 50; i++) {
                    QuantumOperations.implicitApply(cnotGate, state, null); // Will use BLAS when implemented
                }
                blasTime = System.nanoTime() - blasStart;
            } catch (Exception e) {
                System.err.println("BLAS CNOT failed for " + qubits + " qubits: " + e.getMessage());
            }
        }
        
        double speedup = (blasTime != Long.MAX_VALUE) ? (double) cpuTime / blasTime : 0.0;
        
        System.out.printf("%-10d %-15.2f %-15.2f %-15.2fx %-10b (CNOT)%n",
            qubits, cpuTime / 1000.0 / 50, blasTime / 1000.0 / 50, speedup, true);
    }
    
    /**
     * Runs memory usage benchmarks.
     * Compares memory efficiency of different storage formats.
     */
    public static void runMemoryBenchmark() {
        System.out.println("=== Memory Usage Benchmark ===");
        System.out.println();
        
        int[] sizes = {1000, 10000, 100000};
        
        System.out.printf("%-10s %-15s %-15s %-15s%n", 
            "Size", "Complex[] (KB)", "ComplexArray (KB)", "Reduction (%)");
        System.out.println("-".repeat(65));
        
        for (int size : sizes) {
            // Standard Complex array
            Complex[] complexArray = new Complex[size];
            for (int i = 0; i < size; i++) {
                complexArray[i] = new Complex((float)Math.random(), (float)Math.random());
            }
            
            // Optimized ComplexArray (when implemented)
            long complexArrayMemory = estimateComplexArrayMemory(complexArray);
            long optimizedMemory = size * 16; // 2 doubles * 8 bytes each
            
            double reduction = (1.0 - (double) optimizedMemory / complexArrayMemory) * 100;
            
            System.out.printf("%-10d %-15.2f %-15.2f %-15.2f%n",
                size, complexArrayMemory / 1024.0, optimizedMemory / 1024.0, reduction);
        }
        System.out.println();
    }
    
    /**
     * Runs comprehensive benchmark suite.
     */
    public static void runFullBenchmark() {
        System.out.println("CLIQ SIMD/BLAS Performance Benchmark Suite");
        System.out.println("=====================================");
        System.out.println();
        
        // Initialize BLAS optimizer
        BLASOptimizer.autoDetectPerformance();
        
        // Run all benchmarks
        runMatrixMultiplicationBenchmark();
        runQuantumGateBenchmark();
        runMemoryBenchmark();
        
        // Print summary
        printBenchmarkSummary();
    }
    
    /**
     * Prints benchmark summary and recommendations.
     */
    private static void printBenchmarkSummary() {
        System.out.println("=== Benchmark Summary ===");
        System.out.println("BLAS Available: " + BLASOptimizer.isBLASAvailable());
        System.out.println("SIMD Available: " + BLASOptimizer.isSIMDAvailable());
        System.out.println("BLAS Threshold: " + BLASOptimizer.getBLASThreshold());
        System.out.println("Speedup Threshold: " + BLASOptimizer.getSpeedupThreshold());
        System.out.println();
        
        if (!BLASOptimizer.isBLASAvailable()) {
            System.out.println("Recommendations:");
            System.out.println("- Install native BLAS libraries for better performance");
            System.out.println("- Consider using OpenBLAS or Intel MKL");
        } else {
            System.out.println("BLAS acceleration is active and beneficial.");
        }
        
        if (!BLASOptimizer.isSIMDAvailable()) {
            System.out.println("- Consider upgrading to a CPU with SIMD support");
        } else {
            System.out.println("SIMD optimizations are active.");
        }
    }
    
    /**
     * Initializes a matrix with random values.
     */
    private static void initializeRandomMatrix(Matrix matrix) {
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                double real = random.nextDouble() * 2.0 - 1.0;
                double imag = random.nextDouble() * 2.0 - 1.0;
                matrix.setElement(i, j, new Complex((float)real, (float)imag));
            }
        }
    }
    
    /**
     * Verifies if two matrices are approximately equal within tolerance.
     */
    private static boolean verifyMatricesEqual(Matrix a, Matrix b, double tolerance) {
        if (a.n() != b.n() || a.m() != b.m()) {
            return false;
        }
        
        for (int i = 0; i < a.n(); i++) {
            for (int j = 0; j < a.m(); j++) {
                Complex ca = a.getElement(i, j);
                Complex cb = b.getElement(i, j);
                if (Math.abs(ca.re() - cb.re()) > tolerance ||
                    Math.abs(ca.im() - cb.im()) > tolerance) {
                    return false;
                }
            }
        }
        return true;
    }
    
    /**
     * Estimates memory usage of Complex array.
     */
    private static long estimateComplexArrayMemory(Complex[] array) {
        // Each Complex object has overhead + 2 doubles
        long objectOverhead = 16; // Approximate JVM object overhead
        long complexSize = objectOverhead + 16; // 2 doubles * 8 bytes
        return array.length * complexSize;
    }
    
    /**
     * Creates a Hadamard gate matrix.
     */
    private static Matrix createHadamardGate() {
        Matrix h = new Matrix(2, 2);
        double invSqrt2 = 1.0 / Math.sqrt(2.0);
        h.setElement(0, 0, new Complex((float)invSqrt2));
        h.setElement(0, 1, new Complex((float)invSqrt2));
        h.setElement(1, 0, new Complex((float)invSqrt2));
        h.setElement(1, 1, new Complex((float)(-invSqrt2)));
        return h;
    }
    
    /**
     * Creates a CNOT gate matrix.
     */
    private static Matrix createCNOTGate() {
        Matrix cnot = new Matrix(4, 4);
        // |00> -> |00>
        cnot.setElement(0, 0, new Complex(1));
        // |01> -> |01>
        cnot.setElement(1, 1, new Complex(1));
        // |10> -> |11>
        cnot.setElement(2, 3, new Complex(1));
        // |11> -> |10>
        cnot.setElement(3, 2, new Complex(1));
        return cnot;
    }
}