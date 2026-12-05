package CLIQ.CLI;

import Engine.Matrix;
import Engine.Gate;

public class GateOperation {
    private final String gateName;
    private final String controls;
    private final String targets;
    private final int lineNumber;
    private Gate gate; // For compatibility with optimized executor

    public GateOperation(String gateName, String controls, String targets, int lineNumber) {
        this.gateName = gateName;
        this.controls = controls;
        this.targets = targets;
        this.lineNumber = lineNumber;
    }
    
    public GateOperation(Gate gate) {
        this.gate = gate;
        this.gateName = "GATE"; // Simplified for compilation
        this.controls = "";
        this.targets = "";
        this.lineNumber = 0;
    }

    public String getGateName() {
        return gateName;
    }

    public String getControls() {
        return controls;
    }

    public String getTargetsString() {
        return targets;
    }

    public int getLineNumber() {
        return lineNumber;
    }
    
    public boolean isMeasurement() {
        return "MEASUREMENT".equals(gateName);
    }
    
    public boolean isConditional() {
        return "CONDITIONAL".equals(gateName);
    }
    
    public boolean isOracle() {
        return false;
    }

    public boolean isWhile() {
        return false;
    }

    public boolean isInfo() {
        return false;
    }
    
    /**
     * Get the Gate object for this operation
     * Used by optimized shot executor
     */
    public Gate getGate() {
        if (gate != null) {
            return gate;
        }
        
        // Create gate from gate name for compatibility
        // Simplified for now - just use gate description
        gate = new Gate(gateName, gateName);
        return gate;
    }
    
    /**
     * Get target qubits as integer array
     */
    public int[] getTargets() {
        return parseTargets(targets);
    }
    
    /**
     * Parse target string to integer array
     */
    private int[] parseTargets(String targetStr) {
        if (targetStr == null || targetStr.trim().isEmpty()) {
            return new int[0];
        }
        
        String[] parts = targetStr.split(",");
        int[] result = new int[parts.length];
        for (int i = 0; i < parts.length; i++) {
            result[i] = Integer.parseInt(parts[i].trim());
        }
        return result;
    }
    
    /**
     * Get gate matrix from gate name
     */
    private Matrix getGateMatrix(String gateName) {
        // Return null for now - this method needs proper gate matrix definitions
        // The optimization framework will handle gate application differently
        return null;
    }
    
    public boolean isBreak() {
        return "BREAK".equals(gateName);
    }
    
    public boolean isContinue() {
        return "CONTINUE".equals(gateName);
    }

    /**
     * Get raw gate operation string without line numbers or formatting.
     * Used for VQE parameter extraction.
     */
    public String toRawString() {
        if (isMeasurement()) {
            return "MEASURE " + targets;
        }
        return gateName + " " + controls + " " + targets;
    }
    
    @Override
    public String toString() {
        if (isMeasurement()) {
            return String.format("L%d: MEASURE T%s", lineNumber, targets);
        }
        return String.format("L%d: %s C%s T%s", lineNumber, gateName, controls, targets);
    }

    public int getMaxQubitIndex() {
        int maxIndex = -1;
        maxIndex = Math.max(maxIndex, parseQubitIndices(controls));
        maxIndex = Math.max(maxIndex, parseQubitIndices(targets));
        return maxIndex;
    }

    private int parseQubitIndices(String qubitString) {
        if (qubitString == null || qubitString.trim().equals("[]")) {
            return -1;
        }
        
        // Remove brackets
        String cleanedString = qubitString.replaceAll("[\\[\\]]", "").trim();
        if (cleanedString.isEmpty()) {
            return -1;
        }

        int maxIndex = -1;
        String[] parts = cleanedString.split(",");
        
        for (String part : parts) {
            part = part.trim();
            
            // Handle range(start, end) format
            if (part.startsWith("range(") && part.endsWith(")")) {
                String rangeContent = part.substring(6, part.length() - 1);
                String[] rangeParts = rangeContent.split(",");
                
                if (rangeParts.length == 1) {
                    // Handle single value like range(n) equivalent to range(0,n-1)
                    try {
                        int end = Integer.parseInt(rangeParts[0].trim());
                        maxIndex = Math.max(maxIndex, end - 1);
                    } catch (NumberFormatException e) {
                        // Ignore malformed range
                    }
                } else if (rangeParts.length == 2) {
                    try {
                        int start = Integer.parseInt(rangeParts[0].trim());
                        int end = Integer.parseInt(rangeParts[1].trim());
                        // For range(1,4), we want qubits 1,2,3 (exclude end), so max is end-1
                        maxIndex = Math.max(maxIndex, end - 1);
                    } catch (NumberFormatException e) {
                        // Ignore malformed range, will be caught by parser later if it's an issue
                    }
                }
            } else {
                // Handle individual qubit indices
                try {
                    int index = Integer.parseInt(part);
                    maxIndex = Math.max(maxIndex, index);
                } catch (NumberFormatException e) {
                    // Ignore non-integer parts, like gate names or empty strings
                }
            }
        }
        return maxIndex;
    }
    
    /**
     * Get all qubit indices referenced in controls
     */
    public int[] getControlQubits() {
        return parseAllQubitIndices(controls);
    }
    
    /**
     * Get all qubit indices referenced in targets
     */
    public int[] getTargetQubits() {
        return parseAllQubitIndices(targets);
    }
    
    protected int[] parseAllQubitIndices(String qubitString) {
        if (qubitString == null || qubitString.trim().equals("[]")) {
            return new int[0];
        }
        
        // Remove brackets
        String cleanedString = qubitString.replaceAll("[\\[\\]]", "").trim();
        if (cleanedString.isEmpty()) {
            return new int[0];
        }

        java.util.List<Integer> indices = new java.util.ArrayList<>();
        
        // Check if the entire content is a single range first
        if (cleanedString.startsWith("range(") && cleanedString.endsWith(")")) {
            String rangeContent = cleanedString.substring(6, cleanedString.length() - 1);
            String[] rangeParts = rangeContent.split(",");
            
            if (rangeParts.length == 1) {
                // Handle single value like range(n) equivalent to range(0,n-1)
                try {
                    int end = Integer.parseInt(rangeParts[0].trim());
                    for (int i = 0; i < end; i++) {
                        indices.add(i);
                    }
                } catch (NumberFormatException e) {
                    // Ignore malformed range
                }
                } else if (rangeParts.length == 2) {
        try {
            int start = Integer.parseInt(rangeParts[0].trim());
            int end = Integer.parseInt(rangeParts[1].trim());
            
            // Add all qubits in the range (exclude end)
            for (int i = start; i < end; i++) {
                indices.add(i);
            }
        } catch (NumberFormatException e) {
            // Ignore malformed range
        }
    }
        } else {
            // Split by comma and process each part
            String[] parts = cleanedString.split(",");
            
            for (String part : parts) {
                part = part.trim();
                
                // Handle range(start, end) format
                if (part.startsWith("range(") && part.endsWith(")")) {
    String rangeContent = part.substring(6, part.length() - 1);
    String[] rangeParts = rangeContent.split(",");
    
    if (rangeParts.length == 1) {
        // Handle single value like range(n) equivalent to range(0,n-1)
        try {
            int end = Integer.parseInt(rangeParts[0].trim());
            for (int i = 0; i < end; i++) {
                indices.add(i);
            }
        } catch (NumberFormatException e) {
            // Ignore malformed range
        }
    } else if (rangeParts.length == 2) {
        try {
            int start = Integer.parseInt(rangeParts[0].trim());
            int end = Integer.parseInt(rangeParts[1].trim());
            
            // Add all qubits in the range (exclude end)
            for (int i = start; i < end; i++) {
                indices.add(i);
            }
        } catch (NumberFormatException e) {
            // Ignore malformed range
        }
    }
} else {
                // Handle individual qubit indices
                try {
                    int index = Integer.parseInt(part);
                    indices.add(index);
                } catch (NumberFormatException e) {
                    // Ignore non-integer parts
                }
            }
        }
        }
        
        return indices.stream().mapToInt(i -> i).toArray();
    }
}
