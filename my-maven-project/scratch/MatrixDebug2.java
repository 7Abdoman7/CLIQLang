import Engine.*;
import CLIQ.CLI.*;

/**
 * Debug test for matrix retrieval after proper initialization.
 */
public class MatrixDebug2 {
    public static void main(String[] args) throws Exception {
        System.out.println("=== Matrix Debug 2 ===\n");

        // Initialize Mathlib first
        System.out.println("Initializing Mathlib...");
        new Mathlib();

        // Now check if standard gates are defined
        System.out.println("Checking standard gate matrices AFTER Mathlib init:");

        try {
            Matrix h = (Matrix) ExpressionParser.parseExpression("H");
            System.out.println("H matrix found:");
            System.out.println("  Dimension: " + h.n() + "x" + h.m());
            System.out.println("  " + h);
        } catch (Exception e) {
            System.out.println("H matrix not found: " + e.getMessage());
        }

        // Test creating a Gate and getting its matrix
        System.out.println("\nTesting Gate creation:");
        try {
            Gate hGate = new Gate("m", "H");
            System.out.println("H gate description: " + hGate.gate_descr);
            System.out.println("H gate matrix name: " + hGate.matrixName);
            System.out.println("H gate matrix dimension: " + hGate.matrixDimension);

            Matrix hMatrix = hGate.getMatrix();
            if (hMatrix != null) {
                System.out.println("H gate getMatrix(): " + hMatrix);
            } else {
                System.out.println("H gate getMatrix() returned NULL!");
            }
        } catch (Exception e) {
            System.out.println("Error creating H gate: " + e.getMessage());
            e.printStackTrace();
        }

        // Test manual application of H gate to |1⟩
        System.out.println("\nTesting H gate application to |1⟩:");
        try {
            Braket state = new Braket(1, 1); // |1⟩ state
            System.out.println("Initial state |1⟩:");
            printState(state);

            Gate hGate = new Gate("m", "H");
            QuantumOperations.implicitApply(hGate, state, null);

            System.out.println("After H gate (should be |-⟩ = (|0⟩-|1⟩)/√2):");
            printState(state);

            // Check probabilities
            double p0 = state.getElement(0).magnitudeSquared();
            double p1 = state.getElement(1).magnitudeSquared();
            System.out.printf("P(|0⟩) = %.4f, P(|1⟩) = %.4f (should be 0.5, 0.5)\n", p0, p1);
        } catch (Exception e) {
            System.out.println("Error: " + e.getMessage());
            e.printStackTrace();
        }

        // Test full circuit execution
        System.out.println("\n=== Testing full circuit execution ===");
        String circuit = "X [0]\nH [0]\nMEASURE [0]";
        System.out.println("Circuit: " + circuit.replace("\n", " | "));

        java.io.File tempFile = java.io.File.createTempFile("test_", ".cliq");
        tempFile.deleteOnExit();
        try (java.io.FileWriter writer = new java.io.FileWriter(tempFile)) {
            writer.write(circuit);
        }

        CliqParser parser = new CliqParser(tempFile);
        Circuit cliqCircuit = parser.parse();
        CliqExecutor executor = new CliqExecutor(cliqCircuit);

        java.util.Map<String, Integer> counts = executor.executeShotsForVQE(1000);
        System.out.println("Results (1000 shots): " + counts);
        for (java.util.Map.Entry<String, Integer> entry : counts.entrySet()) {
            System.out.printf("  P(%s) = %.1f%%\n", entry.getKey(), entry.getValue() / 10.0);
        }
    }

    private static void printState(Braket state) {
        for (int i = 0; i < state.dimension; i++) {
            Complex c = state.getElement(i);
            System.out.printf("  |%d⟩: %.4f + %.4fi (prob=%.4f)\n",
                i, c.re(), c.im(), c.magnitudeSquared());
        }
    }
}
