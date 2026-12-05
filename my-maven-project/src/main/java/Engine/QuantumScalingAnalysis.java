package Engine;

import static Engine.Complex.*;

/**
 * Analysis of quantum scaling performance issues.
 * Identifies bottlenecks for 20+ qubit systems.
 */
public class QuantumScalingAnalysis {
    
    public static void main(String[] args) {
        System.out.println("=== Quantum Scaling Performance Analysis ===\n");
        
        // Test scaling from 2 to 25 qubits
        testQuantumScaling();
        
        // Identify bottlenecks
        identifyBottlenecks();
        
        // Test memory usage patterns
        testMemoryPatterns();
        
        System.out.println("\n=== Analysis Complete ===");
    }
    
    private static void testQuantumScaling() {
        System.out.println("1. Quantum State Scaling Analysis:");
        
        int[] qubitCounts = {2, 4, 8, 12, 16, 20, 24};
        
        for (int qubits : qubitCounts) {
            int stateSize = 1 << qubits; // 2^qubits
            System.out.println("  " + qubits + " qubits (" + stateSize + " state vectors):");
            
            // Test state vector creation
            long startTime = System.nanoTime();
            Complex[] stateVector = new Complex[stateSize];
            for (int i = 0; i < stateSize; i++) {
                stateVector[i] = new Complex((float)Math.random(), (float)Math.random());
            }
            long creationTime = System.nanoTime();
            
            // Test matrix operations (quantum gate)
            Matrix gate = createRandomGate(stateSize);
            long gateTime = System.nanoTime();
            
            // Test state-gate multiplication
            Complex[] newState = applyGateToState(stateVector, gate);
            long operationTime = System.nanoTime();
            
            System.out.println("    State creation: " + (creationTime - startTime) / 1_000_000 + " ms");
            System.out.println("    Gate creation: " + (gateTime - creationTime) / 1_000_000 + " ms");
            System.out.println("    State operation: " + (operationTime - gateTime) / 1_000_000 + " ms");
            System.out.println("    Memory usage: " + (stateSize * 32) + " bytes");
            System.out.println("    BLAS enabled: " + gate.isUsingBLAS());
            
            // Stop if taking too long
            if ((operationTime - startTime) > 10_000_000_000L) { // 10 seconds
                System.out.println("    ⚠️  Operation too slow, stopping test");
                break;
            }
        }
        
        System.out.println();
    }
    
    private static void identifyBottlenecks() {
        System.out.println("2. Bottleneck Identification:");
        
        System.out.println("  🔍 Potential Issues for 20+ qubits:");
        System.out.println("    • Memory allocation overhead (2^20 = 1M+ elements)");
        System.out.println("    • Cache misses (exceeds L3 cache size)");
        System.out.println("    • Garbage collection pressure");
        System.out.println("    • BLAS threshold not reached for sparse operations");
        System.out.println("    • Matrix multiplication complexity O(n³)");
        System.out.println("    • Memory bandwidth limitations");
        
        System.out.println("  📊 Scaling Analysis:");
        System.out.println("    • 10 qubits: 1,024 elements (fits in cache)");
        System.out.println("    • 15 qubits: 32,768 elements (L2 cache)");
        System.out.println("    • 20 qubits: 1,048,576 elements (exceeds cache)");
        System.out.println("    • 25 qubits: 33,554,432 elements (memory bound)");
        
        System.out.println();
    }
    
    private static void testMemoryPatterns() {
        System.out.println("3. Memory Pattern Analysis:");
        
        // Test different matrix sizes
        int[] sizes = {1024, 4096, 16384, 65536, 262144, 1048576};
        
        for (int size : sizes) {
            System.out.println("  Matrix size: " + size + "x" + size + " (" + (size * size) + " elements):");
            
            // Test standard vs BLAS storage
            Matrix standardMatrix = new Matrix(size, size);
            long standardMemory = standardMatrix.getMemoryUsage();
            
            // Test memory access patterns
            long startTime = System.nanoTime();
            double sum = 0.0;
            for (int i = 0; i < Math.min(size, 1000); i++) {
                for (int j = 0; j < Math.min(size, 1000); j++) {
                    Complex element = standardMatrix.get(i, j);
                    sum += element.magnitudeSquared();
                }
            }
            long accessTime = System.nanoTime();
            
            System.out.println("    Memory usage: " + standardMemory + " bytes");
            System.out.println("    Access time (1000x1000): " + (accessTime - startTime) / 1_000_000 + " ms");
            System.out.println("    BLAS enabled: " + standardMatrix.isUsingBLAS());
            System.out.println("    Elements per byte: " + String.format("%.2f", (double)(size * size) / standardMemory));
            
            if (size > 10000) break; // Avoid too large matrices
        }
        
        System.out.println();
    }
    
    private static Matrix createRandomGate(int size) {
        // Create a simple diagonal gate for testing
        Matrix gate = new Matrix(size, size);
        for (int i = 0; i < size; i++) {
            gate.setComplex(i, i, new Complex((float)Math.random(), (float)Math.random()));
        }
        return gate;
    }
    
    private static Complex[] applyGateToState(Complex[] state, Matrix gate) {
        Complex[] newState = new Complex[state.length];
        
        // Simple matrix-vector multiplication
        for (int i = 0; i < gate.n(); i++) {
            Complex sum = new Complex(0, 0);
            for (int j = 0; j < gate.m(); j++) {
                Complex gateElement = gate.get(i, j);
                Complex stateElement = state[j];
                sum = sum.plus(gateElement.times(stateElement));
            }
            newState[i] = sum;
        }
        
        return newState;
    }
}