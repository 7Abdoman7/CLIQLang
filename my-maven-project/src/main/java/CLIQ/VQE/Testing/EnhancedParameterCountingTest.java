package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.ParameterManager;
import java.util.HashMap;
import java.util.Map;

/**
 * Test enhanced parameter counting with RangeExpansionCalculator integration.
 */
public class EnhancedParameterCountingTest {
    
    public static void main(String[] args) {
        System.out.println("=== Enhanced Parameter Counting Test ===\n");
        
        Map<String, String> definitions = new HashMap<>();
        definitions.put("N", "5");
        definitions.put("START", "1");
        definitions.put("END", "4");
        
        // Test cases
        testBasicMultiTarget(definitions);
        testRangeExpressions(definitions);
        testDefineResolution(definitions);
        testForLoops(definitions);
        testComplexScenarios(definitions);
    }
    
    private static void testBasicMultiTarget(Map<String, String> definitions) {
        System.out.println("Test 1: Basic Multi-Target Gates");
        
        String circuit = "Rx(@) [0,1,2]\nRy(@) [3,4]";
        int estimated = ParameterManager.estimateParameterCount(circuit, definitions);
        
        System.out.println("Circuit: " + circuit);
        System.out.println("Expected: 5 parameters");
        System.out.println("Estimated: " + estimated + " parameters");
        System.out.println("Match: " + (estimated == 5));
        System.out.println();
    }
    
    private static void testRangeExpressions(Map<String, String> definitions) {
        System.out.println("Test 2: Range Expressions");
        
        String circuit = "Ry(@) [range(5)]\nRz(@) [range(1,4)]";
        int estimated = ParameterManager.estimateParameterCount(circuit, definitions);
        
        System.out.println("Circuit: " + circuit);
        System.out.println("Expected: 8 parameters (5 + 3)");
        System.out.println("Estimated: " + estimated + " parameters");
        System.out.println("Match: " + (estimated == 8));
        System.out.println();
    }
    
    private static void testDefineResolution(Map<String, String> definitions) {
        System.out.println("Test 3: DEFINE Resolution");
        
        String circuit = "Rx(@) [range(N)]\nRy(@) [range(START, END)]";
        int estimated = ParameterManager.estimateParameterCount(circuit, definitions);
        
        System.out.println("Circuit: " + circuit);
        System.out.println("Definitions: N=" + definitions.get("N") + ", START=" + definitions.get("START") + ", END=" + definitions.get("END"));
        System.out.println("Expected: 8 parameters (5 + 3)");
        System.out.println("Estimated: " + estimated + " parameters");
        System.out.println("Match: " + (estimated == 8));
        System.out.println();
    }
    
    private static void testForLoops(Map<String, String> definitions) {
        System.out.println("Test 4: For Loops");
        
        String circuit = "for i [range(3)]:\n    Rx(@) [i]\nend";
        int estimated = ParameterManager.estimateParameterCount(circuit, definitions);
        
        System.out.println("Circuit: " + circuit);
        System.out.println("Expected: 3 parameters (1 per iteration × 3 iterations)");
        System.out.println("Estimated: " + estimated + " parameters");
        System.out.println("Match: " + (estimated == 3));
        System.out.println();
    }
    
    private static void testComplexScenarios(Map<String, String> definitions) {
        System.out.println("Test 5: Complex Scenarios");
        
        // Test 5a: Nested loops
        System.out.println("5a: Nested loops");
        String nestedCircuit = "for i [range(2)]:\n    for j [range(2)]:\n        Rx(@) [i,j]\n    end\nend";
        int nestedEstimated = ParameterManager.estimateParameterCount(nestedCircuit, definitions);
        System.out.println("Circuit: " + nestedCircuit);
        System.out.println("Expected: 8 parameters (2 per nested iteration × 4 total)");
        System.out.println("Estimated: " + nestedEstimated + " parameters");
        System.out.println("Match: " + (nestedEstimated == 8));
        
        // Test 5b: Mixed constructs
        System.out.println("\n5b: Mixed constructs");
        String mixedCircuit = "Rx(@) [0,1,2]\nfor i [range(N)]:\n    Ry(@) [i]\nend\nRz(@) [range(1,3)]";
        int mixedEstimated = ParameterManager.estimateParameterCount(mixedCircuit, definitions);
        System.out.println("Circuit: " + mixedCircuit);
        System.out.println("Expected: 11 parameters (3 + 5 + 3)");
        System.out.println("Estimated: " + mixedEstimated + " parameters");
        System.out.println("Match: " + (mixedEstimated == 11));
        
        System.out.println();
    }
}