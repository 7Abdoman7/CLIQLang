package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.VQEExecutor;

/**
 * Debug test to identify why parameters stay at zero.
 */
public class DebugZeroParams {
    
    public static void main(String[] args) {
        System.out.println("=== Debugging Zero Parameter Issue ===");
        
        try {
            // Simple test case that should definitely change parameters
            String hamiltonian = "1.0*Z0";  // Simple Z measurement
            String circuit = "Ry(@) [0]";     // Single parameter rotation
            
            System.out.println("Hamiltonian: " + hamiltonian);
            System.out.println("Circuit: " + circuit);
            System.out.println();
            
            // Create executor and run
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit, false, true, "./debug_results.json");
            
            System.out.println("Starting VQE optimization...");
            System.out.println("Expected: Parameters should move from 0.01 toward π/2 (~1.57) for optimal Z-basis alignment");
            System.out.println();
            
            VQEExecutor.VQEResults results = executor.execute();
            
            if (results != null) {
                System.out.println("=== Results ===");
                System.out.println("Final parameters: " + java.util.Arrays.toString(results.getOptimizedParameters()));
                System.out.println("Optimized energy: " + results.getOptimizedEnergy());
                System.out.println("Analytical energy: " + results.getAnalyticalEnergy());
                System.out.println("Error: " + results.getError());
                
                // Check if parameters changed
                double[] finalParams = results.getOptimizedParameters();
                boolean parametersChanged = false;
                for (double param : finalParams) {
                    if (Math.abs(param) > 0.001) { // More than 0.001
                        parametersChanged = true;
                        break;
                    }
                }
                
                if (!parametersChanged) {
                    System.out.println("\n⚠️  ISSUE CONFIRMED: Parameters did not change significantly!");
                    System.out.println("This indicates a problem with:");
                    System.out.println("1. Objective function not responding to parameter changes");
                    System.out.println("2. Gradient calculation returning zeros");
                    System.out.println("3. Optimization step rejection");
                } else {
                    System.out.println("\n✅ Parameters changed correctly during optimization");
                }
            }
            
        } catch (Exception e) {
            System.err.println("❌ Debug test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}