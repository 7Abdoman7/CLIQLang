package Engine;

import java.util.Vector;

public class ExtendedPerformanceTest {
    public static void main(String[] args) {
        System.out.println("=== Extended Oracle Performance Analysis ===");
        
        // Test performance for higher numbers of variables
        for (int numVars = 13; numVars <= 20; numVars++) {
            if (!testPerformance(numVars)) {
                break;
            }
        }
    }
    
    private static boolean testPerformance(int numVars) {
        System.out.printf("\n--- Testing %d variables ---\n", numVars);
        
        try {
            // Create a simple test case: just the first minterm
            Vector<Integer> minterms = new Vector<>();
            minterms.add(1);
            
            long startTime = System.nanoTime();
            Vector<Integer> result = OracleInputTransform.transform(numVars, minterms);
            long endTime = System.nanoTime();
            
            long durationMs = (endTime - startTime) / 1_000_000;
            long matrixSize = 1L << numVars;
            
            System.out.printf("Variables: %d, Matrix size: %dx%d, Time: %d ms\n", 
                             numVars, matrixSize, matrixSize, durationMs);
            System.out.printf("Result size: %d\n", result.size());
            
            // Memory usage estimation
            long matrixMemory = matrixSize * matrixSize; // bytes for the matrix
            double matrixMemoryMB = matrixMemory / (1024.0 * 1024.0);
            System.out.printf("Estimated matrix memory: %.2f MB\n", matrixMemoryMB);
            
            // Check if we're running out of reasonable memory or time
            if (durationMs > 10000 || matrixMemoryMB > 1000) { // 10 seconds or 1GB
                System.out.println("*** Stopping test - taking too long or too much memory ***");
                return false;
            }
            
            return true;
            
        } catch (OutOfMemoryError e) {
            System.out.println("*** Out of memory error at " + numVars + " variables ***");
            return false;
        } catch (Exception e) {
            System.out.println("*** Error: " + e.getMessage() + " ***");
            return false;
        }
    }
}
