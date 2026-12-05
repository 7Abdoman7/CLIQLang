package Engine;

import java.util.Vector;
import java.util.BitSet;

/**
 * Highly optimized Oracle Input Transform for handling large numbers of qubits (15+).
 * This implementation focuses on core algorithmic improvements:
 * 1. Memory-efficient Walsh-Hadamard Transform using bit operations
 * 2. In-place operations to minimize memory allocation
 * 3. Optimized loop structures and data access patterns
 * 4. BitSet for efficient coefficient tracking
 */
public final class OracleInputTransformFixed {

    // Private constructor to prevent instantiation
    private OracleInputTransformFixed() {}

    /**
     * Optimized transformation from standard minterms to Reed-Muller minterms.
     * 
     * @param numVars Number of input variables
     * @param originalMinterms Vector of original minterm indices
     * @return Vector of Reed-Muller minterm indices
     */
    public static Vector<Integer> transform(int numVars, Vector<Integer> originalMinterms) {
        if (numVars <= 0) {
            return new Vector<>();
        }
        
        if (numVars > 25) {
            System.err.println("Warning: " + numVars + " variables may cause memory issues.");
        }
        
        int tableSize = 1 << numVars;
        
        // Validate input indices and create BitSet for efficient storage
        BitSet validMinterms = new BitSet(tableSize);
        for (int index : originalMinterms) {
            if (index >= 0 && index < tableSize) {
                validMinterms.set(index);
            }
        }
        
        return transformOptimized(numVars, validMinterms);
    }
    
    /**
     * Core optimized transformation logic using BitSet and efficient algorithms
     */
    private static Vector<Integer> transformOptimized(int numVars, BitSet originalMinterms) {
        int tableSize = 1 << numVars;
        
        // Create working array for Walsh-Hadamard Transform
        int[] coefficients = new int[tableSize];
        
        // Initialize from BitSet
        for (int i = 0; i < tableSize; i++) {
            coefficients[i] = originalMinterms.get(i) ? 1 : 0;
        }
        
        // Apply optimized Fast Walsh-Hadamard Transform
        fastWalshHadamardTransform(coefficients, numVars);
        
        // Collect non-zero coefficients (mod 2)
        Vector<Integer> result = new Vector<>();
        for (int i = 0; i < tableSize; i++) {
            if ((coefficients[i] & 1) != 0) { // Check if odd (equivalent to mod 2)
                result.add(i);
            }
        }
        
        return result;
    }
    
    /**
     * Reed-Muller Transform implementation using Walsh-Hadamard Transform.
     * This correctly implements the Reed-Muller transformation matrix.
     */
    private static void fastWalshHadamardTransform(int[] data, int numVars) {
        int size = data.length;
        
        // Apply the correct Reed-Muller transformation
        for (int step = 0; step < numVars; step++) {
            int blockSize = 1 << step;
            int stride = blockSize << 1; // 2 * blockSize
            
            // Process blocks for Reed-Muller transformation
            for (int baseIdx = 0; baseIdx < size; baseIdx += stride) {
                for (int i = 0; i < blockSize; i++) {
                    int idx1 = baseIdx + i;
                    int idx2 = idx1 + blockSize;
                    
                    int val1 = data[idx1];
                    int val2 = data[idx2];
                    
                    // Reed-Muller butterfly operation (XOR based)
                    data[idx1] = val1;
                    data[idx2] = val1 ^ val2; // XOR for Reed-Muller
                }
            }
        }
    }
    
    /**
     * Memory usage estimation utility
     */
    public static void printMemoryEstimate(int numVars) {
        long tableSize = 1L << numVars;
        long memoryBytes = tableSize * 4; // 4 bytes per int
        double memoryMB = memoryBytes / (1024.0 * 1024.0);
        
        System.out.printf("Memory estimate for %d variables:\n", numVars);
        System.out.printf("  Table size: %d elements\n", tableSize);
        System.out.printf("  Memory usage: %.2f MB\n", memoryMB);
        
        if (memoryMB > 1000) {
            System.out.printf("  WARNING: Large memory usage (%.1f GB)\n", memoryMB / 1024.0);
        }
    }
    
    /**
     * Performance test utility
     */
    public static void performanceTest(int maxVars) {
        System.out.println("=== Oracle Transform Performance Test ===");
        
        for (int numVars = 10; numVars <= maxVars; numVars++) {
            System.out.printf("\nTesting %d variables:\n", numVars);
            printMemoryEstimate(numVars);
            
            // Create test data
            Vector<Integer> testMinterms = new Vector<>();
            testMinterms.add(1);
            testMinterms.add(3);
            if (numVars > 2) testMinterms.add(7);
            
            try {
                long startTime = System.nanoTime();
                Vector<Integer> result = transform(numVars, testMinterms);
                long endTime = System.nanoTime();
                
                long durationMs = (endTime - startTime) / 1_000_000;
                System.out.printf("  Execution time: %d ms\n", durationMs);
                System.out.printf("  Result size: %d\n", result.size());
                
                if (durationMs > 5000) {
                    System.out.println("  Performance degraded, stopping test");
                    break;
                }
                
            } catch (OutOfMemoryError e) {
                System.out.printf("  Out of memory at %d variables\n", numVars);
                break;
            }
        }
    }
    
    public static void main(String[] args) {
        // Run the performance test up to 25 variables
        performanceTest(25);
    }
}
