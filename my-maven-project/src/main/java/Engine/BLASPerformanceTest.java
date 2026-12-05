package Engine;

/**
 * Performance test to verify BLAS integration works optimally up to 15 qubits
 * and maintains consistent performance beyond that threshold.
 */
public class BLASPerformanceTest {
    
    public static void main(String[] args) {
        System.out.println("=== BLAS Performance Test for Quantum Operations ===\n");
        
        // Test BLAS system information
        testBLASSystemInfo();
        
        // Test performance at different qubit scales
        testQuantumPerformance();
        
        // Verify BLAS activation thresholds
        testBLASThresholds();
        
        // Test actual quantum gate performance
        testQuantumGatePerformance();
        
        System.out.println("\n=== BLAS Performance Test Complete ===");
    }
    
    private static void testBLASSystemInfo() {
        System.out.println("1. BLAS System Information:");
        try {
            System.out.println("  BLAS Available: " + BLASOptimizer.isBLASAvailable());
            System.out.println("  SIMD Available: " + BLASOptimizer.isSIMDAvailable());
            System.out.println("  BLAS Threshold: " + BLASOptimizer.getBLASThreshold());
            System.out.println("  Speedup Threshold: " + BLASOptimizer.getSpeedupThreshold());
            System.out.println("  System Info: " + BLASOptimizer.getSystemInfo());
        } catch (Exception e) {
            System.out.println("  Error: " + e.getMessage());
        }
        System.out.println();
    }
    
    private static void testQuantumPerformance() {
        System.out.println("2. Quantum Performance Analysis:");
        
        // Test qubit ranges: 5, 10, 12, 14, 15, 16, 18, 20
        int[] qubitTests = {5, 10, 12, 14, 15, 16, 18, 20};
        
        for (int qubits : qubitTests) {
            int stateSize = 1 << qubits; // 2^qubits
            boolean shouldUseBLAS = BLASOptimizer.shouldUseBLAS(stateSize);
            
            System.out.printf("  %2d qubits (%6d dimensions): BLAS=%s%n", 
                qubits, stateSize, shouldUseBLAS ? "✅" : "❌");
            
            // Test matrix operations at this scale
            if (qubits <= 18) { // Limit to reasonable memory usage
                testMatrixOperations(qubits, stateSize);
            }
        }
        System.out.println();
    }
    
    private static void testMatrixOperations(int qubits, int stateSize) {
        try {
            // Create test matrices for quantum operations
            Matrix gateMatrix = new Matrix(2, 2); // Single qubit gate
            Matrix stateMatrix = new Matrix(stateSize, 1); // State vector
            
            // Initialize with simple values
            gateMatrix.setElement(0, 0, new Complex(1, 0));
            gateMatrix.setElement(0, 1, new Complex(0, 0));
            gateMatrix.setElement(1, 0, new Complex(0, 0));
            gateMatrix.setElement(1, 1, new Complex(1, 0));
            
            for (int i = 0; i < Math.min(stateSize, 10); i++) {
                stateMatrix.setElement(i, 0, new Complex((float)(1.0 / Math.sqrt(stateSize)), 0f));
            }
            
            // Test if matrices use BLAS
            boolean gateUsesBLAS = gateMatrix.isUsingBLAS();
            boolean stateUsesBLAS = stateMatrix.isUsingBLAS();
            
            System.out.printf("    Matrix BLAS status: Gate=%s, State=%s%n",
                gateUsesBLAS ? "✅" : "❌", stateUsesBLAS ? "✅" : "❌");
                
        } catch (Exception e) {
            System.out.printf("    Error testing %d qubits: %s%n", qubits, e.getMessage());
        }
    }
    
    private static void testBLASThresholds() {
        System.out.println("3. BLAS Threshold Analysis:");
        
        // Test the critical 15-qubit threshold
        int threshold15 = 1 << 15; // 32768
        int threshold14 = 1 << 14; // 16384
        int threshold16 = 1 << 16; // 65536
        
        System.out.printf("  14 qubits (%5d): BLAS=%s%n", 
            threshold14, BLASOptimizer.shouldUseBLAS(threshold14) ? "✅" : "❌");
        System.out.printf("  15 qubits (%5d): BLAS=%s%n", 
            threshold15, BLASOptimizer.shouldUseBLAS(threshold15) ? "✅" : "❌");
        System.out.printf("  16 qubits (%5d): BLAS=%s%n", 
            threshold16, BLASOptimizer.shouldUseBLAS(threshold16) ? "✅" : "❌");
            
        // Test current threshold vs optimal threshold
        int currentThreshold = BLASOptimizer.getBLASThreshold();
        int recommendedThreshold = 16384; // 2^14 = start enabling BLAS
        
        System.out.println("  Current BLAS threshold: " + currentThreshold);
        System.out.println("  Recommended threshold: " + recommendedThreshold);
        
        if (currentThreshold > recommendedThreshold) {
            System.out.println("  ⚠️  BLAS threshold too high - missing optimization opportunities");
        } else if (currentThreshold < 1024) {
            System.out.println("  ⚠️  BLAS threshold too low - may hurt small matrix performance");
        } else {
            System.out.println("  ✅ BLAS threshold appears reasonable");
        }
        System.out.println();
    }
    
    private static void testQuantumGatePerformance() {
        System.out.println("4. Quantum Gate Performance Test:");
        
        // Test critical qubit ranges around 15
        int[] testQubits = {10, 12, 14, 15, 16, 18};
        
        for (int qubits : testQubits) {
            try {
                long startTime = System.nanoTime();
                
                // Create quantum state
                Braket state = new Braket(qubits);
                
                // Test basic state operations
                Complex[] stateVector = state.getStateVector();
                double norm = 0;
                for (Complex c : stateVector) {
                    norm += c.re() * c.re() + c.im() * c.im();
                }
                
                long endTime = System.nanoTime();
                double durationMs = (endTime - startTime) / 1e6;
                
                System.out.printf("  %2d qubits (%6d dims): %.2fms, norm=%.4f%n", 
                    qubits, stateVector.length, durationMs, norm);
                
            } catch (Exception e) {
                System.out.printf("  %2d qubits: Error - %s%n", qubits, e.getMessage());
            }
        }
        System.out.println();
    }
}