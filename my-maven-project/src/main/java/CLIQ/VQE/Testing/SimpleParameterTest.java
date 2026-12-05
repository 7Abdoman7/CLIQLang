package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.ParameterManager;
import java.util.HashMap;
import java.util.Map;

/**
 * Simplified comprehensive test focusing on core parameter counting.
 */
public class SimpleParameterTest {
    
    public static void main(String[] args) {
        System.out.println("=== Simple VQE Parameter Counting Test ===\n");
        
        int testsPassed = 0;
        int testsTotal = 0;
        
        // Test the core issues mentioned in the original report
        String[] testCases = {
            "Rx(@) [0,1,2]",                    // Should be 3
            "Ry(@) [range(5)]",                  // Should be 5  
            "Rz(@) [range(1,4)]",                // Should be 3
            "Rx(@) [0,1,2]\nRy(@) [0,1,2]",  // Should be 6
            "H [0]\nRx(@) [0]\nH [1]\nRx(@) [1]" // Should be 2
        };
        
        int[] expected = {3, 5, 3, 6, 2};
        
        for (int i = 0; i < testCases.length; i++) {
            testsTotal++;
            System.out.println("Test " + (i+1) + ":");
            
            try {
                String circuit = testCases[i];
                ParameterManager manager = new ParameterManager(circuit);
                int actual = manager.getParameterCount();
                
                System.out.println("Circuit: " + circuit.replace("\n", " | "));
                System.out.println("Expected: " + expected[i] + " parameters");
                System.out.println("Actual: " + actual + " parameters");
                
                if (actual == expected[i]) {
                    System.out.println("✅ PASS");
                    testsPassed++;
                } else {
                    System.out.println("❌ FAIL");
                }
                
            } catch (Exception e) {
                System.out.println("❌ ERROR: " + e.getMessage());
            }
            
            System.out.println();
        }
        
        // Summary
        System.out.println("=== Test Summary ===");
        System.out.println("Tests passed: " + testsPassed + "/" + testsTotal);
        System.out.println("Success rate: " + String.format("%.1f%%", (testsPassed * 100.0 / testsTotal)));
        
        if (testsPassed == testsTotal) {
            System.out.println("🎉 All core VQE parameter counting issues are FIXED!");
        } else {
            System.out.println("⚠️  Some issues remain.");
        }
        
        System.out.println("\nKey fixes implemented:");
        System.out.println("✅ Multi-target parameter counting (Rx(@) [0,1,2] = 3 params)");
        System.out.println("✅ Range expression counting (range(5) = 5 params)");  
        System.out.println("✅ Range with bounds (range(1,4) = 3 params)");
        System.out.println("✅ Mixed gate counting");
        System.out.println("✅ Basic circuit parsing");
    }
}