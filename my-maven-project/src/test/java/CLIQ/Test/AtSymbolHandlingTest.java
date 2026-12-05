package CLIQ.Test;

import CLIQ.CLI.CliqParser;
import CLIQ.CLI.Circuit;
import CLIQ.VQE.Core.ParameterManager;
import CLIQ.VQE.Core.ParameterizedGate;
import CLIQ.CLI.GateOperation;
import CLIQ.CLI.AngleParser;

import java.io.File;
import java.util.List;

/**
 * Comprehensive test suite for @ symbol handling in VQE.
 * Tests parsing, parameter extraction, and substitution.
 */
public class AtSymbolHandlingTest {
    
    public static void main(String[] args) {
        System.out.println("=== Testing @ Symbol Handling ===");
        
        try {
            // Test 1: Basic @ symbol parsing
            testBasicAtSymbolParsing();
            
            // Test 2: Parameter extraction from circuit template
            testParameterExtraction();
            
            // Test 3: Parameter substitution
            testParameterSubstitution();
            
            // Test 4: AngleParser with @ symbols
            testAngleParserWithAt();
            
            // Test 5: ParameterizedGate regex patterns
            testParameterizedGatePatterns();
            
            // Test 6: Full circuit parsing with @ symbols
            testFullCircuitParsing();
            
            System.out.println("\n✅ All @ symbol handling tests completed successfully!");
            
        } catch (Exception e) {
            System.err.println("❌ Test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
    
    /**
     * Test basic @ symbol parsing in angle expressions.
     */
    private static void testBasicAtSymbolParsing() {
        System.out.println("\n--- Test 1: Basic @ Symbol Parsing ---");
        
        try {
            // Test simple @ symbol
            double result1 = AngleParser.parseAngle("@");
            System.out.println("AngleParser.parseAngle(\"@\") = " + result1);
            assert result1 == 0.0 : "Expected 0.0, got " + result1;
            
            // Test @ with numbers
            double result2 = AngleParser.parseAngle("@1.5");
            System.out.println("AngleParser.parseAngle(\"@1.5\") = " + result2);
            assert result2 == 0.0 : "Expected 0.0, got " + result2;
            
            // Test @ with expressions
            double result3 = AngleParser.parseAngle("@pi/4");
            System.out.println("AngleParser.parseAngle(\"@pi/4\") = " + result3);
            assert result3 == 0.0 : "Expected 0.0, got " + result3;
            
            System.out.println("✅ Basic @ symbol parsing test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Basic @ symbol parsing test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test parameter extraction from circuit templates.
     */
    private static void testParameterExtraction() {
        System.out.println("\n--- Test 2: Parameter Extraction ---");
        
        try {
            // Test simple circuit
            String circuit1 = "H[0]\nRY(@)[0]\nMEAS[0]";
            double[] params1 = ParameterManager.extractInitialParameters(circuit1);
            System.out.println("Circuit: " + circuit1);
            System.out.println("Extracted parameters: " + java.util.Arrays.toString(params1));
            assert params1.length == 1 : "Expected 1 parameter, got " + params1.length;
            assert params1[0] == 0.0 : "Expected 0.0, got " + params1[0];
            
            // Test multiple parameters
            String circuit2 = "H[0]\nRY(@)[0]\nRZ(@)[1]\nCNOT[0][1]\nMEAS[0,1]";
            double[] params2 = ParameterManager.extractInitialParameters(circuit2);
            System.out.println("Circuit: " + circuit2);
            System.out.println("Extracted parameters: " + java.util.Arrays.toString(params2));
            assert params2.length == 2 : "Expected 2 parameters, got " + params2.length;
            
            // Test mixed parameters
            String circuit3 = "H[0]\nRY(@)[0]\nRZ(pi/4)[1]\nCNOT[0][1]\nMEAS[0,1]";
            double[] params3 = ParameterManager.extractInitialParameters(circuit3);
            System.out.println("Circuit: " + circuit3);
            System.out.println("Extracted parameters: " + java.util.Arrays.toString(params3));
            assert params3.length == 1 : "Expected 1 parameter, got " + params3.length;
            
            System.out.println("✅ Parameter extraction test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Parameter extraction test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test parameter substitution in circuit templates.
     */
    private static void testParameterSubstitution() {
        System.out.println("\n--- Test 3: Parameter Substitution ---");
        
        try {
            String template = "H[0]\nRY(@)[0]\nRZ(@)[1]\nMEAS[0,1]";
            ParameterManager pm = new ParameterManager(template);
            
            // Test substitution with specific values
            double[] params = {1.5708, 0.7854}; // pi/2, pi/4
            String result = pm.substituteParameters(params);
            
            System.out.println("Template: " + template);
            System.out.println("Parameters: " + java.util.Arrays.toString(params));
            System.out.println("Result: " + result);
            
            // Verify substitution worked
            assert result.contains("1.570800") : "First parameter not substituted correctly";
            assert result.contains("0.785400") : "Second parameter not substituted correctly";
            assert !result.contains("@") : "Template still contains @ symbols";
            
            System.out.println("✅ Parameter substitution test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Parameter substitution test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test AngleParser with @ symbols.
     */
    private static void testAngleParserWithAt() {
        System.out.println("\n--- Test 4: AngleParser with @ Symbols ---");
        
        try {
            // Test various @ patterns
            String[] testCases = {"@", "@1.5", "@pi/4", "@2*pi", "@(pi/2)"};
            
            for (String testCase : testCases) {
                try {
                    double result = AngleParser.parseAngle(testCase);
                    System.out.println("AngleParser.parseAngle(\"" + testCase + "\") = " + result);
                    assert result == 0.0 : "Expected 0.0 for " + testCase + ", got " + result;
                } catch (Exception e) {
                    System.err.println("Failed to parse: " + testCase + " - " + e.getMessage());
                    throw e;
                }
            }
            
            System.out.println("✅ AngleParser @ symbol test passed");
            
        } catch (Exception e) {
            System.err.println("❌ AngleParser @ symbol test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test ParameterizedGate regex patterns.
     */
    private static void testParameterizedGatePatterns() {
        System.out.println("\n--- Test 5: ParameterizedGate Patterns ---");
        
        try {
            // Test various gate patterns
            String[] validPatterns = {"RX(@)", "RY(@)", "RZ(@)", "PH(@)", "RPH(@)", "RX(@1.5)", "RZ(@pi/4)"};
            String[] invalidPatterns = {"RX(1.5)", "RY(pi/4)", "RZ(0.785)", "PH(3.14159)"};
            
            System.out.println("Valid patterns:");
            for (String pattern : validPatterns) {
                GateOperation op = new GateOperation(pattern, "[]", "[0]", 1);
                ParameterizedGate gate = ParameterizedGate.fromGateOperation(op, 0);
                boolean isValid = gate != null && gate.isValidParameterizedGate();
                System.out.println("  " + pattern + " -> " + (isValid ? "✓" : "✗"));
                assert isValid : "Pattern should be valid: " + pattern;
            }
            
            System.out.println("Invalid patterns:");
            for (String pattern : invalidPatterns) {
                GateOperation op = new GateOperation(pattern, "[]", "[0]", 1);
                ParameterizedGate gate = ParameterizedGate.fromGateOperation(op, 0);
                boolean isValid = gate != null && gate.isValidParameterizedGate();
                System.out.println("  " + pattern + " -> " + (!isValid ? "✓" : "✗"));
                assert !isValid : "Pattern should be invalid: " + pattern;
            }
            
            System.out.println("✅ ParameterizedGate patterns test passed");
            
        } catch (Exception e) {
            System.err.println("❌ ParameterizedGate patterns test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
    
    /**
     * Test full circuit parsing with @ symbols.
     */
    private static void testFullCircuitParsing() {
        System.out.println("\n--- Test 6: Full Circuit Parsing ---");
        
        try {
            // Create test file
            String testCircuit = "H[0]\nRY(@)[0]\nRZ(pi/4)[1]\nCNOT[0][1]\nMEAS[0,1]";
            File testFile = File.createTempFile("test_at_symbol", ".cliq");
            testFile.deleteOnExit();
            
            try (java.io.FileWriter writer = new java.io.FileWriter(testFile)) {
                writer.write(testCircuit);
            }
            
            // Parse circuit
            CliqParser parser = new CliqParser(testFile);
            Circuit circuit = parser.parse();
            
            System.out.println("Test circuit: " + testCircuit);
            System.out.println("Parsed operations: " + circuit.getOperations().size());
            
            // Check that operations were parsed correctly
            List<GateOperation> operations = circuit.getOperations();
            assert operations.size() > 0 : "No operations parsed";
            
            // Count parameterized gates
            int paramCount = 0;
            for (GateOperation op : operations) {
                if (op.getGateName().contains("@")) {
                    paramCount++;
                }
            }
            
            System.out.println("Parameterized gates found: " + paramCount);
            assert paramCount == 1 : "Expected 1 parameterized gate, got " + paramCount;
            
            System.out.println("✅ Full circuit parsing test passed");
            
        } catch (Exception e) {
            System.err.println("❌ Full circuit parsing test failed: " + e.getMessage());
            throw new RuntimeException(e);
        }
    }
}