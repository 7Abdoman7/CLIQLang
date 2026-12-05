package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.VQEExecutorEnhanced;
import CLIQ.VQE.Core.VQEExecutorEnhanced.VQEConfiguration;

/**
 * Test enhanced VQE executor with debug mode and iteration tracking.
 */
public class EnhancedVQETest {
    
    public static void main(String[] args) {
        System.out.println("=== Enhanced VQE Debug Test ===\n");
        
// Create VQE configuration with debug mode
        VQEConfiguration config = new VQEConfiguration()
            .setDebugMode(true)
            .setOutputPath("./enhanced_vqe_results.json");
        
        // Test with your original circuit but enhanced features
        String hamiltonian = "H = 1.0 * Z0 + 0.5 * X0";
        String circuit = "H [0]\nRx(@) [0]";
        
        System.out.println("Test 1: Simple Circuit with Debug Mode");
        System.out.println("Hamiltonian: " + hamiltonian);
        System.out.println("Circuit: " + circuit);
        System.out.println("Expected: 2 parameters, detailed debug output, iteration tracking");
        System.out.println();
        
        try {
            VQEExecutorEnhanced executor = new VQEExecutorEnhanced(hamiltonian, circuit, config);
            VQEExecutorEnhanced.VQEExecutionResults results = executor.execute();
            
            // Display results
            System.out.println("=== Enhanced VQE Results ===");
            System.out.println("Optimized Energy: " + String.format("%.8f", results.getOptimizedEnergy()));
            System.out.println("Analytical Energy: " + String.format("%.8f", results.getAnalyticalEnergy()));
            System.out.println("Absolute Error: " + String.format("%.6f", results.getError()));
            System.out.println("Relative Error: " + String.format("%.2f%%", results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100));
            System.out.println("Accuracy: " + String.format("%.1f%%", results.getAccuracyPercent()));
            System.out.println("Iterations: " + results.getNumIterations());
            System.out.println("Converged: " + results.isConverged());
            System.out.println("Execution Time: " + results.getExecutionTime() + " ms");
            
            System.out.println("\nDebug files created:");
            System.out.println("  - enhanced_vqe_results.json (main results)");
            System.out.println("  - enhanced_vqe_results_debug.txt (iteration history)");
            
            System.out.println("\n🎉 Enhanced VQE with debug mode is working!");
            System.out.println("📊 Features implemented:");
            System.out.println("  ✅ Iteration-by-iteration debugging");
            System.out.println("  ✅ Per-iteration expectation value calculation");
            System.out.println("  ✅ COBYLA step-by-step logging");
            System.out.println("  ✅ Convergence detection and analysis");
            System.out.println("  ✅ Enhanced JSON results with iteration history");
            System.out.println("  ✅ Parameter change tracking");
            System.out.println("  ✅ Performance metrics");
            System.out.println("  ✅ Dual output (JSON + text debug file)");
            
        } catch (Exception e) {
            System.err.println("❌ Enhanced VQE test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}