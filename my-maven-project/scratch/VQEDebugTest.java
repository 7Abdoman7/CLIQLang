import CLIQ.VQE.Hamiltonian.*;
import CLIQ.VQE.Calculation.ExpectationValueCalculator;
import CLIQ.VQE.Core.ParameterManager;

/**
 * Debug test for VQE expectation value calculation.
 * Tests with known analytical values.
 */
public class VQEDebugTest {
    public static void main(String[] args) {
        System.out.println("=== VQE Debug Test ===\n");

        // Test case: H = 1.0*Z0 + 0.5*X0
        // Analytical ground state energy = -sqrt(1^2 + 0.5^2) = -1.118
        String hamiltonianString = "1.0*Z0 + 0.5*X0";
        String circuitTemplate = "Ry(@) [0]";

        System.out.println("Hamiltonian: " + hamiltonianString);
        System.out.println("Circuit: " + circuitTemplate);
        System.out.println();

        // Parse Hamiltonian
        int numQubits = QubitCalculator.calculateQubits(hamiltonianString);
        java.util.List<PauliOperator> operators = HamiltonianParser.parse(hamiltonianString, numQubits);
        Hamiltonian hamiltonian = new Hamiltonian(operators, numQubits, hamiltonianString);

        System.out.println("Parsed Hamiltonian:");
        System.out.println("  Number of qubits: " + hamiltonian.getNumQubits());
        System.out.println("  Number of terms: " + hamiltonian.getOperators().size());
        for (PauliOperator op : hamiltonian.getOperators()) {
            System.out.println("  Term: " + op.toString() + " (coeff=" + op.getCoefficient() +
                             ", qubits=" + java.util.Arrays.toString(op.getQubitIndices()) +
                             ", paulis=" + java.util.Arrays.toString(op.getPauliStrings()) + ")");
        }
        System.out.println();

        // Test expectation values at specific angles
        double[] testAngles = {0.0, Math.PI/4, Math.PI/2, Math.PI, 3*Math.PI/2, 2*Math.PI};

        System.out.println("Expected vs Computed Expectation Values:");
        System.out.println("=========================================");

        for (double theta : testAngles) {
            // Analytical expectation value for |ψ⟩ = cos(θ/2)|0⟩ + sin(θ/2)|1⟩
            double cosHalf = Math.cos(theta / 2);
            double sinHalf = Math.sin(theta / 2);

            // ⟨Z⟩ = cos²(θ/2) - sin²(θ/2) = cos(θ)
            double expectZ = cosHalf * cosHalf - sinHalf * sinHalf;

            // ⟨X⟩ = 2*cos(θ/2)*sin(θ/2) = sin(θ)
            double expectX = 2 * cosHalf * sinHalf;

            // ⟨H⟩ = 1.0*⟨Z⟩ + 0.5*⟨X⟩
            double expectedEnergy = 1.0 * expectZ + 0.5 * expectX;

            // Compute using VQE infrastructure
            ParameterManager pm = new ParameterManager(circuitTemplate, "zeros");
            String circuit = pm.substituteParameters(new double[]{theta});

            System.out.printf("θ = %.4f (%.1f°):\n", theta, Math.toDegrees(theta));
            System.out.printf("  State: |ψ⟩ = %.4f|0⟩ + %.4f|1⟩\n", cosHalf, sinHalf);
            System.out.printf("  ⟨Z⟩ = %.6f, ⟨X⟩ = %.6f\n", expectZ, expectX);
            System.out.printf("  Expected ⟨H⟩ = %.6f\n", expectedEnergy);
            System.out.printf("  Substituted circuit: %s\n", circuit.replace("\n", " | "));
            System.out.println();
        }

        // Find optimal angle analytically
        // ⟨H⟩ = cos(θ) + 0.5*sin(θ)
        // d⟨H⟩/dθ = -sin(θ) + 0.5*cos(θ) = 0
        // tan(θ) = 0.5 → θ = atan(0.5) ≈ 0.4636 or θ = π + atan(0.5) ≈ 3.605
        double optimalTheta = Math.PI + Math.atan(0.5);  // Minimum is at π + atan(0.5)
        double minEnergy = Math.cos(optimalTheta) + 0.5 * Math.sin(optimalTheta);

        System.out.println("Analytical minimum:");
        System.out.printf("  Optimal θ = %.6f (%.1f°)\n", optimalTheta, Math.toDegrees(optimalTheta));
        System.out.printf("  Minimum energy = %.6f\n", minEnergy);
        System.out.printf("  -sqrt(1.25) = %.6f\n", -Math.sqrt(1.25));

        System.out.println("\nNow testing actual VQE expectation value calculator...");
        testActualExpectationCalculator(hamiltonian, circuitTemplate);
    }

    private static void testActualExpectationCalculator(Hamiltonian hamiltonian, String circuitTemplate) {
        try {
            ExpectationValueCalculator calculator = new ExpectationValueCalculator(hamiltonian, 1000, false);
            ParameterManager pm = new ParameterManager(circuitTemplate, "zeros");

            ExpectationValueCalculator.CircuitBuilder builder = params -> pm.substituteParameters(params);

            double[] testAngles = {0.0, Math.PI/2, Math.PI, 3.605};

            System.out.println("\nActual VQE Expectation Values:");
            for (double theta : testAngles) {
                double computed = calculator.calculateExpectationValue(new double[]{theta}, builder);
                double expected = Math.cos(theta) + 0.5 * Math.sin(theta);

                System.out.printf("θ = %.4f: Computed = %.6f, Expected = %.6f, Error = %.6f\n",
                    theta, computed, expected, Math.abs(computed - expected));
            }
        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
    }
}
