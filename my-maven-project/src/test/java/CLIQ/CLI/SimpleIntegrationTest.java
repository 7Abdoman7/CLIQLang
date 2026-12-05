package CLIQ.CLI;

import Engine.*;
import java.io.*;
import java.nio.file.*;

/**
 * Simple integration test for the advanced multi-pass compiler
 */
public class SimpleIntegrationTest {
    
    public static void main(String[] args) {
        try {
            System.out.println("=== Simple Integration Test ===");
            
            // Create a simple test file
            String testCode = """
                DEFINE n = 3
                H[range(n)]
                CNOT[0][1]
                CNOT[1][2]
                MEASURE[range(n)]
                """;
            
            Path testFile = Files.createTempFile("test", ".clq");
            Files.write(testFile, testCode.getBytes());
            
            System.out.println("Created test file: " + testFile);
            System.out.println("Test code:");
            System.out.println(testCode);
            
            // Test basic compilation
            System.out.println("\n=== Testing Basic Compilation ===");
            CliqParser parser = new CliqParser(testFile.toFile());
            Circuit circuit = parser.parse();
            
            System.out.println("✓ Basic parsing successful");
            System.out.println("✓ Circuit created with " + circuit.getOperations().size() + " operations");
            
            // Test execution
            System.out.println("\n=== Testing Execution ===");
            CliqExecutor executor = new CliqExecutor(circuit, testFile.toString());
            System.out.println("✓ Executor created successfully");
            
            // Clean up
            Files.deleteIfExists(testFile);
            
            System.out.println("\n=== Test Completed Successfully ===");
            
        } catch (Exception e) {
            System.err.println("Test failed: " + e.getMessage());
            e.printStackTrace();
        }
    }
}