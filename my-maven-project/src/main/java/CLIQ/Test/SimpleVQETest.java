package CLIQ.Test;

import CLIQ.CLI.*;
import java.io.*;
import java.util.*;

public class SimpleVQETest {
    public static void main(String[] args) {
        try {
            // Test VQE with the specified circuit
            File testFile = new File("vqe_test_spec.cliq");
            
            // Parse the circuit
            CliqParser parser = new CliqParser(testFile);
            Circuit circuit = parser.parse();
            
            // Create executor
            CliqExecutor executor = new CliqExecutor(circuit, testFile.getAbsolutePath());
            
            System.out.println("=== VQE Test Results ===");
            System.out.println("File: " + testFile.getName());
            System.out.println("Qubits: " + circuit.getQubitCount());
            System.out.println("Operations: " + circuit.getOperations().size());
            
            // Test parameter counting by creating a circuit template
            StringBuilder circuitTemplate = new StringBuilder();
            int paramCount = 0;
            
            for (GateOperation op : circuit.getOperations()) {
                String opStr = op.toString();
                circuitTemplate.append(opStr).append("\n");
                
                // Count @ parameters
                if (opStr.contains("@")) {
                    int atIndex = opStr.indexOf('@');
                    while (atIndex != -1) {
                        paramCount++;
                        atIndex = opStr.indexOf('@', atIndex + 1);
                    }
                }
            }
            
            System.out.println("Parameters found: " + paramCount);
            System.out.println("Circuit template:");
            System.out.println(circuitTemplate.toString());
            
            // Check if this would be valid for VQE
            if (paramCount > 0) {
                System.out.println("✅ VQE compatible: Has " + paramCount + " parameters");
            } else {
                System.out.println("❌ VQE incompatible: No parameters found");
            }
            
            System.out.println("=== Test completed successfully ===");
            
        } catch (Exception e) {
            System.err.println("❌ Test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}