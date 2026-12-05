package Engine;

import java.util.Vector;

public class OraclePerformanceTest {
    public static void main(String[] args) {
        System.out.println("=== Oracle Performance Analysis ===");
        
        // Test performance for different numbers of variables
        for (int numVars = 1; numVars <= 12; numVars++) {
            if (!testPerformance(numVars)) {
                break; // Stop if performance test indicates timeout
            }
        }
    }
    
    private static boolean testPerformance(int numVars) {
        System.out.printf("\n--- Testing %d variables ---\n", numVars);
        
        // Create a simple test case: just the first minterm
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1); // Just one minterm for simplicity
        
        long startTime = System.nanoTime();
        Vector<Integer> result = OracleInputTransform.transform(numVars, minterms);
        long endTime = System.nanoTime();
        
        long durationMs = (endTime - startTime) / 1_000_000;
        int matrixSize = 1 << numVars;
        
        System.out.printf("Variables: %d, Matrix size: %dx%d, Time: %d ms\n", 
                         numVars, matrixSize, matrixSize, durationMs);
        System.out.printf("Result size: %d\n", result.size());
        
        // Memory usage estimation
        long matrixMemory = (long) matrixSize * matrixSize; // bytes for the matrix
        System.out.printf("Estimated matrix memory: %.2f MB\n", matrixMemory / (1024.0 * 1024.0));
        
        // Stop if it takes too long
        if (durationMs > 5000) { // 5 seconds
            System.out.println("*** Stopping test - taking too long ***");
            return false;
        }
        
        return true;
    }
    
    // Test with more complex oracle patterns
    public static void testComplexOracle(int numVars) {
        System.out.printf("\n=== Complex Oracle Test: %d variables ===\n", numVars);
        
        // Create a more complex oracle with multiple minterms
        Vector<Integer> minterms = new Vector<>();
        int maxMinterms = Math.min(1 << numVars, 100); // Don't add too many
        
        // Add every 4th minterm as an example pattern
        for (int i = 0; i < maxMinterms; i += 4) {
            minterms.add(i);
        }
        
        System.out.printf("Testing with %d minterms\n", minterms.size());
        
        long startTime = System.nanoTime();
        Vector<Integer> result = OracleInputTransform.transform(numVars, minterms);
        long endTime = System.nanoTime();
        
        long durationMs = (endTime - startTime) / 1_000_000;
        System.out.printf("Time: %d ms, Result size: %d\n", durationMs, result.size());
    }
}
