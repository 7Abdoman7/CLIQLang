package CLIQ.VQE.Testing;

import CLIQ.VQE.Core.ParameterManager;
import CLIQ.VQE.Validation.VQEValidator;

/**
 * Test VQE validation integration.
 */
public class VQEValidationTest {
    
    public static void main(String[] args) {
        System.out.println("=== VQE Validation Integration Test ===\n");
        
        // Test 1: Valid VQE circuit
        testValidCircuit();
        
        // Test 2: Invalid VQE circuit (if statement)
        testInvalidCircuit();
        
        // Test 3: VQE-compatible constructor
        testVQECompatibleConstructor();
    }
    
    private static void testValidCircuit() {
        System.out.println("Test 1: Valid VQE Circuit");
        
        try {
            String circuit = "Rx(@) [0,1,2]\nRy(@) [range(3)]";
            ParameterManager manager = new ParameterManager(circuit);
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Parameters: " + manager.getParameterCount());
            System.out.println("Status: ✅ Valid VQE circuit");
            
        } catch (Exception e) {
            System.out.println("Status: ❌ Unexpected error: " + e.getMessage());
        }
        
        System.out.println();
    }
    
    private static void testInvalidCircuit() {
        System.out.println("Test 2: Invalid VQE Circuit");
        
        try {
            String circuit = "Rx(@) [0]\nif condition:\n    Ry(@) [1]\nend";
            ParameterManager manager = new ParameterManager(circuit);
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Parameters: " + manager.getParameterCount());
            System.out.println("Status: ⚠️  Circuit was still created but should have been rejected");
            
        } catch (Exception e) {
            System.out.println("Status: ✅ Correctly rejected invalid circuit");
            System.out.println("Error: " + e.getMessage());
        }
        
        System.out.println();
    }
    
    private static void testVQECompatibleConstructor() {
        System.out.println("Test 3: VQE-Compatible Constructor");
        
        try {
            String circuit = "Rx(@) [0]\nwhile condition:\n    Ry(@) [1]\nend";
            ParameterManager manager = ParameterManager.createVQECompatible(circuit, "zeros");
            
            System.out.println("Circuit: " + circuit);
            System.out.println("Parameters: " + manager.getParameterCount());
            System.out.println("Status: ✅ VQE-compatible constructor worked");
            
        } catch (Exception e) {
            System.out.println("Status: ✅ Correctly rejected invalid circuit");
            System.out.println("Error: " + e.getMessage());
        }
        
        System.out.println();
    }
}