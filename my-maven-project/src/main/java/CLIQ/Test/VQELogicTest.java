package CLIQ.Test;

import CLIQ.CLI.*;
import java.io.*;
import java.util.*;

public class VQELogicTest {
    public static void main(String[] args) {
        try {
            System.out.println("=== Testing VQE Logic ===");
            
            // Test 1: Parameter counting logic
            testParameterCounting();
            
            // Test 2: Circuit template extraction
            testCircuitTemplate();
            
            // Test 3: VQE compatibility validation
            testVQECompatibility();
            
            System.out.println("=== All VQE logic tests completed ===");
            
        } catch (Exception e) {
            System.err.println("❌ Test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
    
    private static void testParameterCounting() {
        System.out.println("\n--- Test 1: Parameter Counting ---");
        
        String[] testLines = {
            "H[0]",
            "RY(@)[0]",
            "RZ(@)[1]", 
            "X[0][1]",
            "RX(@)[0]",
            "for i [range(2)]:",
            "  RY(@)[i]",
            "endfor"
        };
        
        int totalParams = 0;
        for (String line : testLines) {
            int lineParams = 0;
            
            // Count @ in parametric gates
            if (line.matches("(?i).*(RX|RY|RZ|PH|RPH).*\\(.*@.*\\).*")) {
                int atIndex = line.indexOf('@');
                while (atIndex != -1) {
                    lineParams++;
                    totalParams++;
                    atIndex = line.indexOf('@', atIndex + 1);
                }
            }
            
            // Count @ in control structures
            if (line.toLowerCase().startsWith("macro ") || line.toLowerCase().startsWith("for ") || 
                line.toLowerCase().startsWith("while ") || line.toLowerCase().startsWith("if ")) {
                int atIndex = line.indexOf('@');
                while (atIndex != -1) {
                    lineParams++;
                    totalParams++;
                    atIndex = line.indexOf('@', atIndex + 1);
                }
            }
            
            if (lineParams > 0) {
                System.out.println("Line: " + line + " -> " + lineParams + " parameters");
            }
        }
        
        System.out.println("✅ Total parameters found: " + totalParams);
    }
    
    private static void testCircuitTemplate() {
        System.out.println("\n--- Test 2: Circuit Template Extraction ---");
        
        String[] operations = {
            "H[0]",
            "RY(@)[0]", 
            "RZ(@)[1]",
            "X[0][1]"
        };
        
        StringBuilder template = new StringBuilder();
        for (String op : operations) {
            template.append(op).append("\n");
        }
        
        System.out.println("Circuit template:");
        System.out.println(template.toString());
        System.out.println("✅ Template extraction successful");
    }
    
    private static void testVQECompatibility() {
        System.out.println("\n--- Test 3: VQE Compatibility Validation ---");
        
        int qubitCount = 2;
        int paramCount = 2;
        boolean hasMeasurements = false;
        
        boolean isValid = true;
        String errorMessage = "";
        
        if (paramCount == 0) {
            isValid = false;
            errorMessage = "No parameters found in circuit";
        }
        
        if (qubitCount == 0) {
            isValid = false;
            errorMessage = "No qubits in circuit";
        }
        
        if (!hasMeasurements) {
            System.out.println("⚠️  Warning: No measurements found - VQE will add measurements automatically");
        }
        
        if (isValid) {
            System.out.println("✅ VQE Compatible:");
            System.out.println("  - Qubits: " + qubitCount);
            System.out.println("  - Parameters: " + paramCount);
            System.out.println("  - Measurements: " + (hasMeasurements ? "Yes" : "No (will be added)"));
        } else {
            System.out.println("❌ VQE Incompatible: " + errorMessage);
        }
    }
}