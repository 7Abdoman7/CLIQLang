package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.ParameterManager;
import CLIQ.VQE.Core.ParameterizedGate;

/**
 * Test for multi-target parameter counting issues.
 */
public class MultiTargetParameterTest {
    
    public static void main(String[] args) {
        System.out.println("=== Testing Multi-Target Parameter Counting ===\n");
        
        // Test case 1: Rx(@) [0,1,2] - should be 3 parameters
        testMultiTargetParameterCounting();
        
        // Test case 2: Range expressions  
        testRangeParameterCounting();
        
        // Test case 3: For loop with parameters
        testLoopParameterCounting();
    }
    
    private static void testMultiTargetParameterCounting() {
        System.out.println("Test 1: Multi-target gates");
        
        try {
            String circuit = "Rx(@) [0,1,2]\nRy(@) [3,4]";
            ParameterManager manager = new ParameterManager(circuit);
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Expected parameters: 5 (3 for Rx + 2 for Ry)");
            System.out.println("Actual parameters: " + manager.getParameterCount());
            
            double[] params = manager.getInitialParameters();
            System.out.println("Initial parameters length: " + params.length);
            System.out.println("Parameters: " + java.util.Arrays.toString(params));
            
            String substituted = manager.substituteParameters(params);
            System.out.println("Substituted circuit:");
            System.out.println(substituted);
            
        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
        
        System.out.println();
    }
    
    private static void testRangeParameterCounting() {
        System.out.println("Test 2: Range expressions");
        
        try {
            String circuit = "Ry(@) [range(5)]\nRz(@) [range(1,4)]";
            ParameterManager manager = new ParameterManager(circuit);
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Expected parameters: 8 (5 for range(5) + 3 for range(1,4))");
            System.out.println("Actual parameters: " + manager.getParameterCount());
            
            double[] params = manager.getInitialParameters();
            System.out.println("Initial parameters length: " + params.length);
            System.out.println("Parameters: " + java.util.Arrays.toString(params));
            
        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
        
        System.out.println();
    }
    
    private static void testLoopParameterCounting() {
        System.out.println("Test 3: For loops with parameters");
        
        try {
            // Try simpler multi-line string
            String circuit = "for i [range(3)]:\n" +
                          "    Rx(@) [i]\n" +
                          "end";
            ParameterManager manager = new ParameterManager(circuit);
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Expected parameters: 3 (1 per iteration)");
            System.out.println("Actual parameters: " + manager.getParameterCount());
            
            double[] params = manager.getInitialParameters();
            System.out.println("Initial parameters length: " + params.length);
            System.out.println("Parameters: " + java.util.Arrays.toString(params));
            
            String substituted = manager.substituteParameters(params);
            System.out.println("Substituted circuit:");
            System.out.println(substituted);
            
        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
        
        System.out.println();
    }
}