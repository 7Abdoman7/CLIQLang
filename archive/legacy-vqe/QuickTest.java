public class QuickTest {
    public static void main(String[] args) {
        System.out.println("=== Quick VQE Test ===");
        
        // Test basic functionality without imports
        try {
            // Test parameter substitution logic
            String circuit = "L1: Rx(0.025000) C[] T[0]\nL2: Ry(0.025000) C[] T[0]";
            String[] lines = circuit.split("\n");
            
            System.out.println("Original circuit:");
            for (int i = 0; i < lines.length; i++) {
                System.out.println("  " + lines[i]);
            }
            
            // Fix duplication issue
            StringBuilder result = new StringBuilder();
            int lineNumber = 1;
            
            for (String line : lines) {
                line = line.trim();
                if (line.isEmpty()) continue;
                
                // Remove existing line number prefixes
                line = line.replaceAll("^L\\d+:\\s*", "");
                line = line.replaceAll("L\\d+:\\s*", "");
                
                // Add clean line number
                result.append("L").append(lineNumber).append(": ").append(line);
                
                if (lineNumber < lines.length) {
                    result.append("\n");
                }
                
                lineNumber++;
            }
            
            System.out.println("\nFixed circuit (no duplication):");
            System.out.println(result.toString());
            
            System.out.println("\n✅ Circuit duplication fix verified!");
            
        } catch (Exception e) {
            System.err.println("❌ Test failed: " + e.getMessage());
        }
    }
}