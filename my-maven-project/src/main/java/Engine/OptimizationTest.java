package Engine;

/**
 * Simple test to verify optimization is working
 */
public class OptimizationTest {
    public static void main(String[] args) {
        System.out.println("=== Testing Optimization Integration ===");
        
        // Test 15 qubits (should trigger optimization)
        System.out.println("Creating 15-qubit Braket...");
        Braket b = new Braket(15);
        
        // Test 25 qubits (should definitely trigger optimization)
        System.out.println("Creating 25-qubit Braket...");
        Braket b2 = new Braket(25);
        
        System.out.println("=== Test Complete ===");
    }
}