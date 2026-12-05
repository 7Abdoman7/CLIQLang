package CLIQ.Test;

import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Hamiltonian.Hamiltonian;

public class VQETest {
    public static void main(String[] args) {
        // Test case: VQE with Ry(@) ansatz and Hamiltonian 1.0*Z0 + 0.5*X0
        String hamiltonianString = "1.0*Z0 + 0.5*X0";
        String circuitTemplate = "Ry(@) [0]";
        
        System.out.println("Testing VQE with:");
        System.out.println("  Hamiltonian: " + hamiltonianString);
        System.out.println("  Circuit: " + circuitTemplate);
        System.out.println("  Shots: 1024");
        System.out.println("  Iterations: 10");
        
        // Create VQE executor without saving parameters to avoid Gson dependency
        VQEExecutor vqe = new VQEExecutor(hamiltonianString, circuitTemplate, false, "", true);
        vqe.execute();
        
        System.out.println("\nTest completed!");
    }
}