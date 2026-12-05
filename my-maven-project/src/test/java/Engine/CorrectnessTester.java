package Engine;

import java.util.Vector;

public class CorrectnessTester {
    public static void main(String[] args) {
        System.out.println("=== Oracle Transform Correctness Tests ===");
        
        boolean allPassed = true;
        
        // Test 1: Single variable, minterm 1 (function f(x) = x)
        allPassed &= testSingleVariable();
        
        // Test 2: Two variables, XOR function 
        allPassed &= testXORFunction();
        
        // Test 3: Two variables, AND function
        allPassed &= testANDFunction();
        
        // Test 4: Three variables test
        allPassed &= testThreeVariables();
        
        // Test 5: Performance test with 15 variables
        allPassed &= testPerformance15Variables();
        
        if (allPassed) {
            System.out.println("\n✓ All tests PASSED! The Oracle feature is working correctly and can handle 15+ qubits.");
        } else {
            System.out.println("\n✗ Some tests FAILED!");
        }
    }
    
    private static boolean testSingleVariable() {
        System.out.println("\nTest 1: Single variable");
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1);
        Vector<Integer> result = OracleInputTransform.transform(1, minterms);
        
        boolean passed = result.size() == 1 && result.contains(1);
        System.out.println("  Input: [1], Output: " + result + ", Expected: [1] - " + (passed ? "PASS" : "FAIL"));
        return passed;
    }
    
    private static boolean testXORFunction() {
        System.out.println("\nTest 2: XOR function (2 variables)");
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1); // 01
        minterms.add(2); // 10
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        
        boolean passed = result.size() == 2 && result.contains(1) && result.contains(2);
        System.out.println("  Input: [1,2], Output: " + result + ", Expected: [1,2] - " + (passed ? "PASS" : "FAIL"));
        return passed;
    }
    
    private static boolean testANDFunction() {
        System.out.println("\nTest 3: AND function (2 variables)");
        Vector<Integer> minterms = new Vector<>();
        minterms.add(3); // 11
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        
        boolean passed = result.size() == 1 && result.contains(3);
        System.out.println("  Input: [3], Output: " + result + ", Expected: [3] - " + (passed ? "PASS" : "FAIL"));
        return passed;
    }
    
    private static boolean testThreeVariables() {
        System.out.println("\nTest 4: Three variables test");
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1);
        minterms.add(3);
        minterms.add(5);
        minterms.add(7);
        Vector<Integer> result = OracleInputTransform.transform(3, minterms);
        
        boolean passed = result.size() == 1 && result.contains(1);
        System.out.println("  Input: [1,3,5,7], Output: " + result + ", Expected: [1] - " + (passed ? "PASS" : "FAIL"));
        return passed;
    }
    
    private static boolean testPerformance15Variables() {
        System.out.println("\nTest 5: Performance test with 15 variables");
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1);
        minterms.add(3);
        minterms.add(7);
        minterms.add(15);
        
        long startTime = System.nanoTime();
        Vector<Integer> result = OracleInputTransform.transform(15, minterms);
        long endTime = System.nanoTime();
        
        long durationMs = (endTime - startTime) / 1_000_000;
        boolean passed = result.size() > 0 && durationMs < 1000; // Should complete in under 1 second
        
        System.out.println("  15 variables processed in " + durationMs + " ms, result size: " + result.size() + " - " + (passed ? "PASS" : "FAIL"));
        return passed;
    }
}
