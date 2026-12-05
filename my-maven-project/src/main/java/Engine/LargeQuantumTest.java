package Engine;

import static Engine.Complex.*;

/**
 * Test large quantum system optimizations (20+ qubits).
 * Compares performance between standard and optimized approaches.
 */
public class LargeQuantumTest {
    
    public static void main(String[] args) {
        System.out.println("=== Large Quantum System Optimization Test ===\n");
        
        // Test different qubit counts
        int[] qubitCounts = {10, 15, 20, 25};
        
        for (int qubits : qubitCounts) {
            System.out.println("Testing " + qubits + " qubits:");
            testQubitCount(qubits);
            System.out.println();
        }
        
        // Test memory efficiency
        testMemoryEfficiency();
        
        // Test specific optimizations
        testOptimizations();
        
        System.out.println("\n=== Large Quantum System Test Complete ===");
    }
    
    private static void testQubitCount(int numQubits) {
        int stateSize = 1 << numQubits;
        System.out.println("  State size: " + stateSize + " elements");
        System.out.println("  Memory required: " + (stateSize * 16) + " bytes (optimized)");
        
        LargeQuantumOptimizer.PerformanceMonitor monitor = new LargeQuantumOptimizer.PerformanceMonitor();
        monitor.startMonitoring();
        
        try {
            // Test optimized simulator
            LargeQuantumOptimizer.MemoryEfficientSimulator simulator = 
                new LargeQuantumOptimizer.MemoryEfficientSimulator(numQubits);
            
            long initTime = System.nanoTime();
            monitor.recordOperation();
            
            // Apply some gates
            for (int i = 0; i < Math.min(numQubits, 5); i++) {
                simulator.applyHadamard(i);
                monitor.recordOperation();
            }
            
            // Apply some CNOTs
            for (int i = 0; i < Math.min(numQubits - 1, 3); i++) {
                simulator.applyCNOT(i, i + 1);
                monitor.recordOperation();
            }
            
            // Measure
            double[] probabilities = simulator.measureAll();
            monitor.recordOperation();
            
            long endTime = System.nanoTime();
            
            System.out.println("  ✓ Successfully simulated " + numQubits + " qubits");
            System.out.println("  Memory usage: " + simulator.getMemoryUsage() + " bytes");
            System.out.println("  Sample probabilities: " + probabilities[0] + ", " + probabilities[1] + ", " + probabilities[2]);
            
            monitor.printStats("Gate Operations");
            
        } catch (OutOfMemoryError e) {
            System.out.println("  ❌ Out of memory for " + numQubits + " qubits");
            System.out.println("  Required: " + (stateSize * 32) + " bytes (standard)");
        } catch (Exception e) {
            System.out.println("  ❌ Error: " + e.getMessage());
        }
    }
    
    private static void testMemoryEfficiency() {
        System.out.println("Memory Efficiency Comparison:");
        
        int[] qubitCounts = {15, 20, 25, 30};
        
        for (int qubits : qubitCounts) {
            int stateSize = 1 << qubits;
            
            // Standard memory usage
            long standardMemory = stateSize * 32; // Complex objects
            long optimizedMemory = stateSize * 16; // ComplexArray
            
            System.out.println("  " + qubits + " qubits:");
            System.out.println("    Standard: " + formatMemory(standardMemory));
            System.out.println("    Optimized: " + formatMemory(optimizedMemory));
            System.out.println("    Savings: " + String.format("%.1f", (1.0 - (double)optimizedMemory / standardMemory) * 100) + "%");
            
            if (optimizedMemory > 2_000_000_000L) { // 2GB
                System.out.println("    ⚠️  Exceeds practical memory limits");
            }
        }
        
        System.out.println();
    }
    
    private static void testOptimizations() {
        System.out.println("Specific Optimization Tests:");
        
        // Test sparse gate creation
        LargeQuantumOptimizer.PerformanceMonitor monitor = new LargeQuantumOptimizer.PerformanceMonitor();
        monitor.startMonitoring();
        
        int numQubits = 20;
        
        // Test Hadamard gate creation
        long startTime = System.nanoTime();
        Matrix hadamard = LargeQuantumOptimizer.LargeQuantumGates.createHadamard(0, numQubits);
        long hadamardTime = System.nanoTime();
        monitor.recordOperation();
        
        // Test CNOT gate creation
        Matrix cnot = LargeQuantumOptimizer.LargeQuantumGates.createCNOT(0, 1, numQubits);
        long cnotTime = System.nanoTime();
        monitor.recordOperation();
        
        // Test Phase gate creation
        Matrix phase = LargeQuantumOptimizer.LargeQuantumGates.createPhase(0, 3.14159265f / 4, numQubits);
        long phaseTime = System.nanoTime();
        monitor.recordOperation();
        
        System.out.println("  Gate Creation Performance (" + numQubits + " qubits):");
        System.out.println("    Hadamard: " + (hadamardTime - startTime) / 1_000_000 + " ms");
        System.out.println("    CNOT: " + (cnotTime - hadamardTime) / 1_000_000 + " ms");
        System.out.println("    Phase: " + (phaseTime - cnotTime) / 1_000_000 + " ms");
        
        // Test gate sparsity
        System.out.println("  Gate Sparsity Analysis:");
        analyzeSparsity(hadamard, "Hadamard");
        analyzeSparsity(cnot, "CNOT");
        analyzeSparsity(phase, "Phase");
        
        monitor.printStats("Gate Creation");
    }
    
    private static void analyzeSparsity(Matrix gate, String gateName) {
        int totalElements = gate.n() * gate.m();
        int nonZeroElements = 0;
        
        for (int i = 0; i < Math.min(gate.n(), 1000); i++) {
            for (int j = 0; j < Math.min(gate.m(), 1000); j++) {
                Complex element = gate.get(i, j);
                if (Math.abs(element.re()) > 1e-12 || Math.abs(element.im()) > 1e-12) {
                    nonZeroElements++;
                }
            }
        }
        
        double sparsity = 1.0 - (double)nonZeroElements / (Math.min(gate.n(), 1000) * Math.min(gate.m(), 1000));
        
        System.out.println("    " + gateName + ": " + String.format("%.1f", sparsity * 100) + "% sparse");
    }
    
    private static String formatMemory(long bytes) {
        if (bytes < 1024) {
            return bytes + " B";
        } else if (bytes < 1024 * 1024) {
            return String.format("%.1f KB", bytes / 1024.0);
        } else if (bytes < 1024 * 1024 * 1024) {
            return String.format("%.1f MB", bytes / (1024.0 * 1024.0));
        } else {
            return String.format("%.1f GB", bytes / (1024.0 * 1024.0 * 1024.0));
        }
    }
}