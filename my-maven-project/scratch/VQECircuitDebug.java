import CLIQ.VQE.Hamiltonian.*;
import CLIQ.VQE.Calculation.ExpectationValueCalculator;
import CLIQ.VQE.Core.ParameterManager;

/**
 * Debug the circuit being built for VQE measurement.
 */
public class VQECircuitDebug {
    public static void main(String[] args) throws Exception {
        System.out.println("=== VQE Circuit Debug ===\n");

        String hamiltonianString = "1.0*Z0 + 0.5*X0";
        String circuitTemplate = "Ry(@) [0]";

        int numQubits = QubitCalculator.calculateQubits(hamiltonianString);
        java.util.List<PauliOperator> operators = HamiltonianParser.parse(hamiltonianString, numQubits);
        Hamiltonian hamiltonian = new Hamiltonian(operators, numQubits, hamiltonianString);

        ParameterManager pm = new ParameterManager(circuitTemplate, "zeros");
        double theta = Math.PI; // Test at θ=π

        System.out.println("Testing at θ = π");
        System.out.println("Expected ⟨Z⟩ = -1, ⟨X⟩ = 0");
        System.out.println("Expected ⟨H⟩ = 1.0*(-1) + 0.5*(0) = -1.0\n");

        // Manually build the circuits that would be used for each term
        for (PauliOperator term : hamiltonian.getOperators()) {
            System.out.println("=== Term: " + term + " ===");

            StringBuilder circuit = new StringBuilder();

            // Add state preparation
            String prep = pm.substituteParameters(new double[]{theta});
            circuit.append(prep);
            if (!prep.endsWith("\n")) circuit.append("\n");

            // Add basis change gates
            int[] qubitIndices = term.getQubitIndices();
            for (int i = 0; i < term.getNumQubits(); i++) {
                char pauli = term.getPauliStrings()[i].charAt(0);
                int qubit = qubitIndices[i];

                switch (pauli) {
                    case 'X':
                        circuit.append(String.format("H [%d]\n", qubit));
                        break;
                    case 'Y':
                        circuit.append(String.format("Rz(-1.570796) [%d]\n", qubit));
                        circuit.append(String.format("H [%d]\n", qubit));
                        break;
                    case 'Z':
                        // No basis change needed
                        break;
                }
            }

            // Add measurement
            for (int i = 0; i < term.getNumQubits(); i++) {
                if (!term.getPauliStrings()[i].equals("I")) {
                    circuit.append(String.format("MEASURE [%d]\n", qubitIndices[i]));
                }
            }

            System.out.println("Circuit:");
            System.out.println(circuit.toString());

            // Execute circuit directly
            java.io.File tempFile = java.io.File.createTempFile("debug_circuit_", ".cliq");
            tempFile.deleteOnExit();
            try (java.io.FileWriter writer = new java.io.FileWriter(tempFile)) {
                writer.write(circuit.toString());
            }

            CLIQ.CLI.CliqParser parser = new CLIQ.CLI.CliqParser(tempFile);
            CLIQ.CLI.Circuit cliqCircuit = parser.parse();
            CLIQ.CLI.CliqExecutor executor = new CLIQ.CLI.CliqExecutor(cliqCircuit);

            System.out.println("Executing 100 shots...");
            java.util.Map<String, Integer> counts = executor.executeShotsForVQE(100);
            System.out.println("Results: " + counts);

            // Calculate expectation
            double expectation = 0.0;
            for (java.util.Map.Entry<String, Integer> entry : counts.entrySet()) {
                String bitString = entry.getKey();
                int count = entry.getValue();
                double probability = count / 100.0;

                int outcome = Integer.parseInt(bitString, 2);
                double eigenvalue = (outcome == 0) ? 1.0 : -1.0;
                expectation += probability * eigenvalue;
            }
            System.out.println("Computed ⟨" + term.getPauliStrings()[0] + "⟩ = " + expectation);
            System.out.println();
        }
    }
}
