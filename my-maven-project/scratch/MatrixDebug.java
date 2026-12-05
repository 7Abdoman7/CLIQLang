import Engine.*;

/**
 * Debug test for matrix retrieval.
 */
public class MatrixDebug {
    public static void main(String[] args) {
        System.out.println("=== Matrix Debug ===\n");

        // Check if standard gates are defined
        System.out.println("Checking standard gate matrices:");

        try {
            Matrix h = (Matrix) ExpressionParser.parseExpression("H");
            System.out.println("H matrix: " + h);
            System.out.println("  Dimension: " + h.n() + "x" + h.m());
        } catch (Exception e) {
            System.out.println("H matrix not found: " + e.getMessage());
        }

        try {
            Matrix x = (Matrix) ExpressionParser.parseExpression("X");
            System.out.println("X matrix: " + x);
        } catch (Exception e) {
            System.out.println("X matrix not found: " + e.getMessage());
        }

        try {
            Matrix z = (Matrix) ExpressionParser.parseExpression("Z");
            System.out.println("Z matrix: " + z);
        } catch (Exception e) {
            System.out.println("Z matrix not found: " + e.getMessage());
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
                System.out.println("H gate getMatrix():\n" + hMatrix);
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
            System.out.printf("P(|0⟩) = %.4f, P(|1⟩) = %.4f\n", p0, p1);
        } catch (Exception e) {
            System.out.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
    }

    private static void printState(Braket state) {
        for (int i = 0; i < state.dimension; i++) {
            Complex c = state.getElement(i);
            if (c.magnitudeSquared() > 1e-10) {
                System.out.printf("  |%d⟩: %.4f + %.4fi (prob=%.4f)\n",
                    i, c.re(), c.im(), c.magnitudeSquared());
            }
        }
    }
}
