package Engine;

import java.util.Vector;

public class UltimateScalabilityTestFixed {
    public static void main(String[] args) {
        System.out.println("=== Ultimate Scalability Test ===");
        System.out.println("Testing the optimized Reed-Muller transformation with high variable counts");
        
        // Test performance for very high numbers of variables
        for (int numVars = 15; numVars <= 25; numVars++) {
            if (!testPerformance(numVars)) {
                break;
            }
        }
        
        System.out.println("\n=== Memory Usage Comparison ===");
        System.out.println("Old method (full matrix): O(4^n) = O(2^(2n)) memory");
        System.out.println("New method (FWHT): O(2^n) memory");
        System.out.println("For n=15: Old = 1GB matrix, New = 32KB vector");
        System.out.println("For n=20: Old = 1TB matrix, New = 1MB vector");
    }
    
    private static boolean testPerformance(int numVars) {
        System.out.printf("\n--- Testing %d variables ---\n", numVars);
        
        try {
            // Test with multiple minterms for a more realistic scenario
            Vector<Integer> minterms = new Vector<>();
            int maxSize = 1 << numVars;
            
            // Add some minterms (every 16th for variety)
            for (int i = 1; i < Math.min(maxSize, 1000); i += 16) {
                minterms.add(i);
            }
            
            System.out.printf("Testing with %d minterms out of %d possible\n", 
                             minterms.size(), maxSize);
            
            // Warm up
            OracleInputTransform.transform(numVars, minterms);
            
            // Measure performance
            long startTime = System.nanoTime();
            Vector<Integer> result = OracleInputTransform.transform(numVars, minterms);
            long endTime = System.nanoTime();
            
            long durationMs = (endTime - startTime) / 1_000_000;
            long tableSize = 1L << numVars;
            
            System.out.printf("Variables: %d, Table size: %d, Time: %d ms\n", 
                             numVars, tableSize, durationMs);
            System.out.printf("Result size: %d\n", result.size());
            
            // Memory usage estimation (only for the truth table, not the full matrix!)
            double tableMemoryMB = tableSize / (1024.0 * 1024.0);
            System.out.printf("Actual memory used: %.2f MB (truth table only)\n", tableMemoryMB);
            
            // Performance metrics
            if (durationMs > 0) {
                double throughput = (double) tableSize / durationMs; // operations per ms
                System.out.printf("Throughput: %.0f operations/ms\n", throughput);
            }
            
            // Stop if performance degrades too much or memory becomes unreasonable
            if (durationMs > 30000 || tableMemoryMB > 512) { // 30 seconds or 512MB
                System.out.println("*** Stopping test - performance or memory limit reached ***");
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
