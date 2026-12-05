package CLIQ.Test;

import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Core.ParameterManager;

import java.io.File;
import java.io.FileWriter;

/**
 * Test VQE functionality with mixed @ and fixed parameters.
 * Verifies that VQE can handle circuits with both parameterized and fixed gates.
 */
public class VQEMixedParametersTest {
    
    public static void main(String[] args) {
        System.out.println("=== Testing VQE with Mixed @ and Fixed Parameters ===");
        
        try {
            // Test 1: Simple mixed parameter circuit
            testSimpleMixedCircuit();
            
            // Test 2: Complex VQE ansatz with mixed parameters
            testComplexMixedAnsatz();
            
            // Test 3: Parameter extraction and substitution
            testParameterExtractionAndSubstitution();
            
            System.out.println("\n✅ All VQE mixed parameter tests completed successfully!");
            
        } catch (Exception e) {
            System.err.println("❌ VQE mixed parameter test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
    
    /**
     * Test simple circuit with mixed @ and fixed parameters.
     */
    private static void testSimpleMixedCircuit() {
        System.out.println("\n--- Test 1: Simple Mixed Parameter Circuit ---");
        
        try {
            String circuit = "H[0]\nRY(@)[0]\nRZ(pi/4)[1]\nCNOT[0][1]\nMEAS[0,1]";
            String hamiltonian = "Z0 Z1"; // Simple 2-qubit Hamiltonian
            
            System.out.println("Circuit:");
            System.out.println(circuit);
            System.out.println("Hamiltonian: " + hamiltonian);
            
            // Test parameter extraction
            ParameterManager pm = new ParameterManager(circuit);
            double[] initialParams = pm.getInitialParameters();
            System.out.println("Initial parameters: " + java.util.Arrays.toString(initialParams));
            
            // Test parameter substitution
            double[] testParams = {1.5708}; // pi/2
            String substitutedCircuit = pm.substituteParameters(testParams);
            System.out.println("Substituted circuit:");
            System.out.println(substitutedCircuit);
            
            // Verify substitution worked correctly
            assert substitutedCircuit.contains("1.570800") : "Parameter not substituted correctly";
            assert substitutedCircuit.contains("pi/4") : "Fixed parameter was modified";
            assert !substitutedCircuit.contains("@") : "@ symbols remain after substitution";
            
            System.out.println("✅ Simple mixed parameter circuit test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Simple mixed parameter circuit test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test complex VQE ansatz with mixed parameters.
     */
    private static void testComplexMixedAnsatz() {
        System.out.println("\n--- Test 2: Complex Mixed Parameter Ansatz ---");
        
        try {
            String circuit = "DEFINE N = 3\n" +
                           "DEFINE LAYERS = 2\n" +
                           "\n" +
                           "for layer [range(LAYERS)]:\n" +
                           "    for q [range(N)]:\n" +
                           "        H[q]\n" +
                           "        RY(@)[q]\n" +
                           "        RZ(@)[q]\n" +
                           "    endfor\n" +
                           "    for q [range(N-1)]:\n" +
                           "        CNOT[q][q+1]\n" +
                           "    endfor\n" +
                           "endfor\n" +
                           "\n" +
                           "# Add some fixed rotation gates\n" +
                           "RZ(pi/6)[0]\n" +
                           "RZ(pi/3)[1]\n" +
                           "RZ(pi/2)[2]\n" +
                           "\n" +
                           "MEAS[range(N)]";
            
            String hamiltonian = "1.0 * Z0 + 0.5 * Z1 + 0.3 * Z2 + 0.2 * X0 X1 + 0.1 * X1 X2";
            
            System.out.println("Circuit:");
            System.out.println(circuit);
            System.out.println("Hamiltonian: " + hamiltonian);
            
            // Create temporary file
            File tempFile = File.createTempFile("mixed_vqe_test", ".cliq");
            tempFile.deleteOnExit();
            
            try (FileWriter writer = new FileWriter(tempFile)) {
                writer.write(circuit);
            }
            
            // Test VQE execution
            System.out.println("Running VQE optimization...");
            VQEExecutor vqeExecutor = new VQEExecutor(hamiltonian, circuit, true, "./test_mixed_vqe_results.json");
            
            VQEExecutor.VQEResults results = vqeExecutor.execute();
            
            if (results != null) {
                System.out.println("VQE Results:");
                System.out.println("  Optimized energy: " + results.getOptimizedEnergy());
                System.out.println("  Analytical energy: " + results.getAnalyticalEnergy());
                System.out.println("  Error: " + results.getError());
                System.out.println("  Accuracy: " + results.getAccuracyPercent() + "%");
                System.out.println("  Execution time: " + results.getExecutionTime() + " ms");
                System.out.println("  Optimized parameters: " + java.util.Arrays.toString(results.getOptimizedParameters()));
                
                // Verify results are reasonable
                assert results.getOptimizedEnergy() != Double.NaN : "Optimized energy is NaN";
                assert results.getOptimizedParameters() != null : "Optimized parameters are null";
                assert results.getOptimizedParameters().length > 0 : "No optimized parameters";
                
                System.out.println("✅ Complex mixed parameter ansatz test passed");
            } else {
                throw new RuntimeException("VQE execution returned null results");
            }
            
        } catch (Exception e) {
            System.err.println("❌ Complex mixed parameter ansatz test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test parameter extraction and substitution accuracy.
     */
    private static void testParameterExtractionAndSubstitution() {
        System.out.println("\n--- Test 3: Parameter Extraction and Substitution Accuracy ---");
        
        try {
            // Test various circuit patterns
            String[] testCircuits = {
                "RY(@)[0]",
                "RY(@)[0]\nRZ(@)[1]",
                "H[0]\nRY(@)[0]\nRZ(pi/4)[1]\nCNOT[0][1]",
                "RX(@)[0]\nRY(@)[1]\nRZ(@)[2]\nPH(@)[3]",
                "for q [range(4)]:\n    RY(@)[q]\nendfor"
            };
            
            for (int i = 0; i < testCircuits.length; i++) {
                String circuit = testCircuits[i];
                System.out.println("Test circuit " + (i + 1) + ":");
                System.out.println(circuit);
                
                // Extract parameters
                ParameterManager pm = new ParameterManager(circuit);
                double[] params = pm.getInitialParameters();
                System.out.println("  Extracted " + params.length + " parameters");
                
                // Test substitution
                if (params.length > 0) {
                    double[] testParams = new double[params.length];
                    for (int j = 0; j < testParams.length; j++) {
                        testParams[j] = (j + 1) * Math.PI / 4; // pi/4, pi/2, 3pi/4, etc.
                    }
                    
                    String substituted = pm.substituteParameters(testParams);
                    System.out.println("  Substituted with: " + java.util.Arrays.toString(testParams));
                    
                    // Verify no @ symbols remain
                    assert !substituted.contains("@") : "Circuit still contains @ symbols after substitution";
                    
                    // Verify parameter values appear
                    for (int j = 0; j < testParams.length; j++) {
                        String expectedValue = String.format("%.6f", testParams[j]);
                        assert substituted.contains(expectedValue) : 
                            "Parameter value " + expectedValue + " not found in substituted circuit";
                    }
                }
                
                System.out.println("  ✓ Passed");
            }
            
            System.out.println("✅ Parameter extraction and substitution accuracy test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Parameter extraction and substitution accuracy test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
}