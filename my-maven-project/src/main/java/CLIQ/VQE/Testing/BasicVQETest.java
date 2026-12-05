package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.VQEExecutor;

public class BasicVQETest {
    
    public static void main(String[] args) {
        System.out.println("=== Basic VQE Test ===\n");
        
        // Test with the Hamiltonian that was causing issues
        String hamiltonian = "H = 1.0 * Z0 + 0.5 * X0";
        String circuit = "H [0]\nRx(@) [0]";
        
        System.out.println("Hamiltonian: " + hamiltonian);
        System.out.println("Circuit: " + circuit);
        System.out.println();
        
        try {
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit);
            VQEExecutor.VQEResults results = executor.execute();
            
            System.out.println("=== VQE Results ===");
            System.out.println("Optimized Energy: " + String.format("%.8f", results.getOptimizedEnergy()));
            System.out.println("Analytical Energy: " + String.format("%.8f", results.getAnalyticalEnergy()));
            System.out.println("Absolute Error: " + String.format("%.6f", results.getError()));
            System.out.println("Relative Error: " + String.format("%.2f%%", results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100));
            System.out.println("Accuracy: " + String.format("%.1f%%", results.getAccuracyPercent()));
            System.out.println("Iterations: " + results.getNumIterations());
            // Converged status not available in basic results
            
        } catch (Exception e) {
            System.err.println("❌ VQE test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}