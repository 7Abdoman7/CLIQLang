import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Core.VQEExecutor.VQEResults;

/**
 * Advanced VQE tests with 2-qubit systems and more complex Hamiltonians.
 *
 * Hamiltonian format: coefficient*PauliOperator (use * between multi-qubit operators)
 * Circuit format: GATE [controls] [targets] or GATE(param) [targets]
 * CNOT = X [control] [target]
 */
public class VQEAdvancedTest {
    public static void main(String[] args) {
        System.out.println("=== Advanced VQE Tests ===\n");

        // Test 1: Simple 2-qubit Ising model
        test1_IsingModel();

        // Test 2: 2-qubit Heisenberg XXZ model
        test2_HeisenbergModel();

        // Test 3: H2 molecule (simplified)
        test3_H2Molecule();

        // Test 4: Transverse field Ising model
        test4_TransverseIsing();

        System.out.println("\n=== All Advanced Tests Complete ===");
    }

    private static void test1_IsingModel() {
        System.out.println("╔══════════════════════════════════════════════════════════════╗");
        System.out.println("║ Test 1: 2-Qubit Ising Model                                  ║");
        System.out.println("║ H = -1.0*Z0*Z1 + 0.5*X0 + 0.5*X1                             ║");
        System.out.println("╚══════════════════════════════════════════════════════════════╝\n");

        // Note: Use Z0*Z1 (with asterisk) for two-qubit terms
        String hamiltonian = "-1.0*Z0*Z1 + 0.5*X0 + 0.5*X1";

        // Start with H gates to create superposition, then parameterized rotations
        // Ground state is close to (|00⟩ + |11⟩)/√2 with small X perturbation
        String circuit =
            "H [0]\n" +          // Create superposition
            "H [1]\n" +
            "Ry(@) [0]\n" +      // Fine-tune
            "Ry(@) [1]\n" +
            "X [0] [1]\n" +      // Entangle
            "Ry(@) [0]\n" +
            "Ry(@) [1]";

        runVQE("Ising Model", hamiltonian, circuit);
    }

    private static void test2_HeisenbergModel() {
        System.out.println("\n╔══════════════════════════════════════════════════════════════╗");
        System.out.println("║ Test 2: 2-Qubit Heisenberg XXZ Model                         ║");
        System.out.println("║ H = 1.0*X0*X1 + 1.0*Y0*Y1 + 0.5*Z0*Z1                        ║");
        System.out.println("╚══════════════════════════════════════════════════════════════╝\n");

        String hamiltonian = "1.0*X0*X1 + 1.0*Y0*Y1 + 0.5*Z0*Z1";

        // Ansatz with more parameters for better expressibility
        String circuit =
            "Ry(@) [0]\n" +
            "Ry(@) [1]\n" +
            "X [0] [1]\n" +      // CNOT
            "Rz(@) [0]\n" +
            "Rz(@) [1]\n" +
            "Ry(@) [0]\n" +
            "Ry(@) [1]";

        runVQE("Heisenberg XXZ", hamiltonian, circuit);
    }

    private static void test3_H2Molecule() {
        System.out.println("\n╔══════════════════════════════════════════════════════════════╗");
        System.out.println("║ Test 3: Simplified H2 Molecule                               ║");
        System.out.println("║ H = 0.4*Z0 - 0.4*Z1 + 0.2*Z0*Z1 + 0.1*X0*X1                  ║");
        System.out.println("╚══════════════════════════════════════════════════════════════╝\n");

        // Simplified H2 Hamiltonian
        String hamiltonian = "0.4*Z0 - 0.4*Z1 + 0.2*Z0*Z1 + 0.1*X0*X1";

        // UCCSD-inspired ansatz
        String circuit =
            "X [1]\n" +           // Start in |01⟩ (HF state approximation)
            "Ry(@) [0]\n" +
            "Ry(@) [1]\n" +
            "X [0] [1]\n" +       // CNOT
            "Ry(@) [0]\n" +
            "Ry(@) [1]\n" +
            "X [1] [0]\n" +       // CNOT reversed
            "Rz(@) [0]\n" +
            "Rz(@) [1]";

        runVQE("H2 Molecule", hamiltonian, circuit);
    }

    private static void test4_TransverseIsing() {
        System.out.println("\n╔══════════════════════════════════════════════════════════════╗");
        System.out.println("║ Test 4: Transverse Field Ising Model                         ║");
        System.out.println("║ H = -1.0*Z0*Z1 - 0.5*X0 - 0.5*X1                             ║");
        System.out.println("╚══════════════════════════════════════════════════════════════╝\n");

        String hamiltonian = "-1.0*Z0*Z1 - 0.5*X0 - 0.5*X1";

        // Start with H gates for superposition, then parameterized rotations
        String circuit =
            "H [0]\n" +          // Create superposition
            "H [1]\n" +
            "Ry(@) [0]\n" +      // Fine-tune
            "Ry(@) [1]\n" +
            "X [0] [1]\n" +      // Entangle
            "Ry(@) [0]\n" +
            "Ry(@) [1]";

        runVQE("Transverse Ising", hamiltonian, circuit);
    }

    private static void runVQE(String testName, String hamiltonian, String circuit) {
        System.out.println("Hamiltonian: " + hamiltonian);
        System.out.println("Circuit:\n" + circuit);
        System.out.println();

        try {
            // Run VQE with quiet mode disabled to see progress
            VQEExecutor executor = new VQEExecutor(hamiltonian, circuit, false, "./vqe_results.json", false);
            VQEResults results = executor.execute();

            if (results != null) {
                System.out.println("\n┌────────────────────────────────────────┐");
                System.out.println("│ " + testName + " Results");
                System.out.println("├────────────────────────────────────────┤");
                System.out.printf("│ Optimized Energy:  %12.6f        │%n", results.getOptimizedEnergy());
                System.out.printf("│ Analytical Energy: %12.6f        │%n", results.getAnalyticalEnergy());
                System.out.printf("│ Absolute Error:    %12.6f        │%n", results.getError());
                System.out.printf("│ Accuracy:          %12.2f%%       │%n", results.getAccuracyPercent());
                System.out.printf("│ Execution Time:    %12d ms     │%n", results.getExecutionTime());
                System.out.println("└────────────────────────────────────────┘");
            } else {
                System.out.println("VQE execution failed for " + testName);
            }
        } catch (Exception e) {
            System.err.println("Error in " + testName + ": " + e.getMessage());
            e.printStackTrace();
        }
    }
}
