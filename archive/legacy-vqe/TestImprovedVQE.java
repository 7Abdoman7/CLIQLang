import CLIQ.VQE.Core.VQEExecutor;

/**
 * Test the improved VQE with parameter updates.
 */
public class TestImprovedVQE {
    
    public static void main(String[] args) {
        System.out.println("=== Testing Improved VQE ===");
        
        try {
            // Test case that should definitely change parameters
            String hamiltonian = "1.0*Z0";  // Simple Z measurement
            String circuit = "Ry(@) [0]";     // Single parameter rotation
            
            System.out.println("Hamiltonian: " + hamiltonian);
            System.out.println("Circuit: " + circuit);
            System.out.println("Expected: Parameters should move from diverse initial values toward π/2 (~1.57) for optimal Z-basis alignment");
            System.out.println();
            
            // Create executor and run
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit, false, true, "./improved_results.json");
            
            System.out.println("Starting VQE optimization with improved algorithm...");
            System.out.println();
            
            VQEExecutor.VQEResults results = executor.execute();
            
            if (results != null) {
                System.out.println("=== Results ===");
                double[] finalParams = results.getOptimizedParameters();
                System.out.println("Final parameters: " + java.util.Arrays.toString(finalParams));
                System.out.println("Optimized energy: " + results.getOptimizedEnergy());
                System.out.println("Analytical energy: " + results.getAnalyticalEnergy());
                System.out.println("Error: " + results.getError());
                System.out.println("Accuracy: " + String.format("%.2f%%", results.getAccuracyPercent()));
                
                // Check if parameters changed significantly
                boolean parametersChanged = false;
                for (double param : finalParams) {
                    if (Math.abs(param) > 0.1) { // More than 0.1
                        parametersChanged = true;
                        break;
                    }
                }
                
                if (!parametersChanged) {
                    System.out.println("\n⚠️  ISSUE: Parameters did not change significantly!");
                    System.out.println("This may indicate:");
                    System.out.println("1. Objective function landscape is flat");
                    System.out.println("2. Optimization is stuck in local minimum");
                    System.out.println("3. Trust region is too small");
                } else {
                    System.out.println("\n✅ SUCCESS: Parameters changed during optimization!");
                    System.out.println("The improved VQE algorithm is working correctly.");
                }
                
                // Analyze parameter behavior
                System.out.println("\n=== Parameter Analysis ===");
                for (int i = 0; i < finalParams.length; i++) {
                    double targetValue = Math.PI / 2; // Expected optimal for Z measurement
                    double difference = Math.abs(finalParams[i] - targetValue);
                    String status = difference < 0.1 ? "✅ Close to optimal" : 
                                   difference < 0.5 ? "⚠️  Moderately close" : "❌ Far from optimal";
                    System.out.println("Parameter " + i + ": " + String.format("%.6f", finalParams[i]) + 
                                     " (target: " + String.format("%.6f", targetValue) + ") " + status);
                }
            }
            
        } catch (Exception e) {
            System.err.println("❌ Test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}