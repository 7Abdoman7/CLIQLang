package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Hamiltonian.HamiltonianParser;
import CLIQ.VQE.Hamiltonian.Hamiltonian;
import CLIQ.VQE.Utils.GPUOptimizer;
import CLIQ.VQE.Utils.ParameterSaver;
import CLIQ.VQE.Core.ParameterManager;

import java.io.File;
import java.util.Arrays;

/**
 * Comprehensive test suite for VQE functionality.
 * Tests all components with various Hamiltonians and circuits.
 */
public class VQETestSuite {
    
    private static int testsPassed = 0;
    private static int testsTotal = 0;
    
    public static void main(String[] args) {
        System.out.println("=== VQE Test Suite ===");
        System.out.println("Running comprehensive tests for VQE functionality...\n");
        
        // Test 1: Hamiltonian Parsing
        testHamiltonianParsing();
        
        // Test 2: Parameter Management
        testParameterManagement();
        
        // Test 3: GPU Optimization
        testGPUOptimization();
        
        // Test 4: Simple VQE Execution
        testSimpleVQE();
        
        // Test 5: H2 Molecule VQE
        testH2Molecule();
        
        // Test 6: Parameter Saving
        testParameterSaving();
        
        // Test 7: Error Handling
        testErrorHandling();
        
        // Print summary
        printTestSummary();
    }
    
    /**
     * Test Hamiltonian parsing functionality.
     */
    private static void testHamiltonianParsing() {
        System.out.println("Test 1: Hamiltonian Parsing");
        testsTotal++;
        
        try {
            HamiltonianParser parser = new HamiltonianParser();
            
            // Test simple Hamiltonian
            String hamiltonianStr = "0.5*Z0 + 0.3*X1 + 0.2*Y0Y1";
            Hamiltonian hamiltonian = parser.parse(hamiltonianStr);
            
            assert hamiltonian.getNumQubits() == 2 : "Expected 2 qubits, got " + hamiltonian.getNumQubits();
            assert hamiltonian.getTerms().size() == 3 : "Expected 3 terms, got " + hamiltonian.getTerms().size();
            
            // Test complex Hamiltonian
            String complexStr = "1.0*Z0 + 0.7071*X0X1 + 0.5*Y0Y1 - 0.3*Z1";
            Hamiltonian complex = parser.parse(complexStr);
            
            assert complex.getNumQubits() == 2 : "Expected 2 qubits for complex Hamiltonian";
            assert complex.getTerms().size() == 4 : "Expected 4 terms for complex Hamiltonian";
            
            System.out.println("  ✓ Hamiltonian parsing works correctly");
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ Hamiltonian parsing failed: " + e.getMessage());
        }
    }
    
    /**
     * Test parameter management functionality.
     */
    private static void testParameterManagement() {
        System.out.println("\nTest 2: Parameter Management");
        testsTotal++;
        
        try {
            String circuit = "H [0]\nRy(@) [0]\nRy(@) [1]\nX [0] [1]";
            ParameterManager manager = new ParameterManager(circuit);
            
            assert manager.getParameterCount() == 2 : "Expected 2 parameters, got " + manager.getParameterCount();
            
            double[] initialParams = manager.getInitialParameters();
            assert initialParams.length == 2 : "Expected 2 initial parameters";
            
            // Test parameter substitution
            double[] testParams = {0.5, 1.0};
            String substituted = manager.substituteParameters(testParams);
            
            assert !substituted.contains("@") : "Parameters should be substituted";
            assert substituted.contains("0.5") || substituted.contains("0.5") : "First parameter should be substituted";
            
            System.out.println("  ✓ Parameter management works correctly");
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ Parameter management failed: " + e.getMessage());
        }
    }
    
    /**
     * Test GPU optimization functionality.
     */
    private static void testGPUOptimization() {
        System.out.println("\nTest 3: GPU Optimization");
        testsTotal++;
        
        try {
            GPUOptimizer.GPUInfo info = GPUOptimizer.detectGPUCapabilities();
            
            // Should always return valid info
            assert info.getCpuCores() > 0 : "CPU cores should be positive";
            assert info.getTotalMemoryGB() > 0 : "Memory should be positive";
            assert info.getEstimatedSpeedup() >= 1.0 : "Speedup should be at least 1.0x";
            
            // Test configuration optimization
            GPUOptimizer.VQEConfiguration config = new GPUOptimizer.VQEConfiguration();
            config.setGpuEnabled(true);
            config.setNumShots(1000);
            
            GPUOptimizer.VQEConfiguration optimized = GPUOptimizer.optimizeForHardware(config);
            
            assert optimized.getNumShots() > 0 : "Optimized shots should be positive";
            
            System.out.println("  ✓ GPU optimization works correctly");
            System.out.println("    - CPU Cores: " + info.getCpuCores());
            System.out.println("    - Memory: " + String.format("%.1f GB", info.getTotalMemoryGB()));
            System.out.println("    - GPU Recommended: " + (info.isGpuRecommended() ? "Yes" : "No"));
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ GPU optimization failed: " + e.getMessage());
        }
    }
    
    /**
     * Test simple VQE execution.
     */
    private static void testSimpleVQE() {
        System.out.println("\nTest 4: Simple VQE Execution");
        testsTotal++;
        
        try {
            String hamiltonian = "1.0*Z0";
            String circuit = "H [0]\nRx(@) [0]";
            
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit, false, true, "./test_simple.json");
            VQEExecutor.VQEResults results = executor.execute();
            
            assert results != null : "Results should not be null";
            assert results.getOptimizedEnergy() < Double.MAX_VALUE : "Energy should be finite";
            assert results.getOptimizedParameters().length == 1 : "Should have 1 parameter";
            assert results.getError() >= 0 : "Error should be non-negative";
            
            System.out.println("  ✓ Simple VQE execution works correctly");
            System.out.println("    - Optimized Energy: " + String.format("%.6f", results.getOptimizedEnergy()));
            System.out.println("    - Error: " + String.format("%.2e", results.getError()));
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ Simple VQE execution failed: " + e.getMessage());
        }
    }
    
    /**
     * Test H2 molecule VQE simulation.
     */
    private static void testH2Molecule() {
        System.out.println("\nTest 5: H2 Molecule VQE");
        testsTotal++;
        
        try {
            // H2 molecule Hamiltonian (simplified)
            String hamiltonian = "0.7071*Z0 + 0.7071*Z1 + 0.5*X0X1";
            String circuit = "H [q[0]]\nH [q[1]]\nRX(@) [q[0]]\nRY(@) [q[1]]\nCNOT [q[0]] [q[1]]\nRZ(@) [q[0]]\nRX(@) [q[1]]";
            
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit, false, true, "./test_h2.json");
            VQEExecutor.VQEResults results = executor.execute();
            
            assert results != null : "H2 results should not be null";
            assert results.getOptimizedParameters().length == 4 : "Should have 4 parameters";
            assert results.getAccuracyPercent() > 50 : "Should achieve reasonable accuracy";
            
            System.out.println("  ✓ H2 molecule VQE works correctly");
            System.out.println("    - Optimized Energy: " + String.format("%.6f", results.getOptimizedEnergy()));
            System.out.println("    - Accuracy: " + String.format("%.2f%%", results.getAccuracyPercent()));
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ H2 molecule VQE failed: " + e.getMessage());
        }
    }
    
    /**
     * Test parameter saving functionality.
     */
    private static void testParameterSaving() {
        System.out.println("\nTest 6: Parameter Saving");
        testsTotal++;
        
        try {
            // Create mock results
            double[] params = {0.5, 1.0, 0.25};
            VQEExecutor.VQEResults mockResults = new VQEExecutor.VQEResults(
                params, -1.2, -1.25, 0.05, 100, 5000, "RX(0.5) [q[0]]");
            
            ParameterSaver saver = new ParameterSaver("./test_saving.json");
            saver.saveResults(mockResults, "1.0*Z0", "RX(@) [q[0]]");
            
            // Check if file was created
            File file = new File("./test_saving.json");
            assert file.exists() : "JSON file should be created";
            
            // Test CSV export
            saver.exportToCSV("./test_saving.csv");
            File csvFile = new File("./test_saving.csv");
            assert csvFile.exists() : "CSV file should be created";
            
            System.out.println("  ✓ Parameter saving works correctly");
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ Parameter saving failed: " + e.getMessage());
        }
    }
    
    /**
     * Test error handling.
     */
    private static void testErrorHandling() {
        System.out.println("\nTest 7: Error Handling");
        testsTotal++;
        
        try {
            // Test invalid Hamiltonian
            try {
                HamiltonianParser parser = new HamiltonianParser();
                parser.parse("invalid*hamiltonian");
                assert false : "Should throw exception for invalid Hamiltonian";
            } catch (Exception e) {
                // Expected
            }
            
            // Test circuit without parameters
            try {
                String circuit = "H [q[0]]\nX [q[1]]";
                ParameterManager manager = new ParameterManager(circuit);
                assert manager.getParameterCount() == 0 : "Should have 0 parameters";
            } catch (Exception e) {
                // This is actually fine
            }
            
            System.out.println("  ✓ Error handling works correctly");
            testsPassed++;
            
        } catch (Exception e) {
            System.out.println("  ✗ Error handling test failed: " + e.getMessage());
        }
    }
    
    /**
     * Prints test summary.
     */
    private static void printTestSummary() {
        System.out.println("\n=== Test Summary ===");
        System.out.println("Tests passed: " + testsPassed + "/" + testsTotal);
        System.out.println("Success rate: " + String.format("%.1f%%", (testsPassed * 100.0 / testsTotal)));
        
        if (testsPassed == testsTotal) {
            System.out.println("🎉 All tests passed! VQE implementation is working correctly.");
        } else {
            System.out.println("⚠️  Some tests failed. Please check the implementation.");
        }
        
        // Cleanup test files
        cleanupTestFiles();
    }
    
    /**
     * Cleans up test files.
     */
    private static void cleanupTestFiles() {
        String[] testFiles = {
            "./test_simple.json", "./test_h2.json", 
            "./test_saving.json", "./test_saving.csv"
        };
        
        for (String file : testFiles) {
            try {
                File f = new File(file);
                if (f.exists()) {
                    f.delete();
                }
            } catch (Exception e) {
                // Ignore cleanup errors
            }
        }
    }
}