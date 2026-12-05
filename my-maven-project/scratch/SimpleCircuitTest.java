/**
 * Test circuit execution directly to verify H gate works.
 */
public class SimpleCircuitTest {
    public static void main(String[] args) throws Exception {
        System.out.println("=== Simple Circuit Test ===\n");

        // Test 1: Direct H gate application
        String circuit1 = "Ry(3.141593) [0]\nH [0]\nMEASURE [0]";
        System.out.println("Test 1 - Circuit:");
        System.out.println(circuit1);
        testCircuit(circuit1);

        // Test 2: Using the format from ParameterManager
        String circuit2 = "Ry(3.141593) [] [0]\nH [0]\nMEASURE [0]";
        System.out.println("\nTest 2 - Circuit with [] notation:");
        System.out.println(circuit2);
        testCircuit(circuit2);

        // Test 3: Just H gate on |1⟩
        String circuit3 = "X [0]\nH [0]\nMEASURE [0]";
        System.out.println("\nTest 3 - X then H (should give 50/50):");
        System.out.println(circuit3);
        testCircuit(circuit3);

        // Test 4: Just Ry(pi) then measure
        String circuit4 = "Ry(3.141593) [0]\nMEASURE [0]";
        System.out.println("\nTest 4 - Ry(pi) alone (should give 100% |1⟩):");
        System.out.println(circuit4);
        testCircuit(circuit4);
    }

    private static void testCircuit(String circuitCode) throws Exception {
        java.io.File tempFile = java.io.File.createTempFile("test_circuit_", ".cliq");
        tempFile.deleteOnExit();
        try (java.io.FileWriter writer = new java.io.FileWriter(tempFile)) {
            writer.write(circuitCode);
        }

        CLIQ.CLI.CliqParser parser = new CLIQ.CLI.CliqParser(tempFile);
        CLIQ.CLI.Circuit circuit = parser.parse();

        System.out.println("Parsed operations:");
        for (int i = 0; i < circuit.getOperations().size(); i++) {
            System.out.println("  " + i + ": " + circuit.getOperations().get(i));
        }

        CLIQ.CLI.CliqExecutor executor = new CLIQ.CLI.CliqExecutor(circuit);
        java.util.Map<String, Integer> counts = executor.executeShotsForVQE(1000);
        System.out.println("Results (1000 shots): " + counts);

        // Calculate probabilities
        for (java.util.Map.Entry<String, Integer> entry : counts.entrySet()) {
            double prob = entry.getValue() / 1000.0;
            System.out.printf("  P(%s) = %.1f%%\n", entry.getKey(), prob * 100);
        }
    }
}
