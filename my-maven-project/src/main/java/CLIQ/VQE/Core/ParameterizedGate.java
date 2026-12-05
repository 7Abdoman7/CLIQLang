package CLIQ.VQE.Core;

import CLIQ.CLI.GateOperation;

/**
 * Represents a gate with one or more trainable parameters marked with '@'.
 * Examples: Rx(@), Rz(@1.5), Ph(@), RPh(@)
 */
public class ParameterizedGate {
    private final String gateType;
    private final int[] controls;
    private final int[] targets;
    private final int parameterIndex;
    private final int lineNumber;
    private String originalGateName;
    private double currentValue;
    private boolean isFixed;
    
    /**
     * Create a parameterized gate.
     * 
     * @param gateType Type of gate (Rx, Ry, Rz, Ph, RPh)
     * @param controls Control qubit indices
     * @param targets Target qubit indices
     * @param parameterIndex Index of this parameter in the parameter vector
     * @param lineNumber Line number in original source file
     */
    public ParameterizedGate(String gateType, int[] controls, int[] targets, 
                         int parameterIndex, int lineNumber) {
        this.gateType = gateType;
        this.controls = controls.clone();
        this.targets = targets.clone();
        this.parameterIndex = parameterIndex;
        this.lineNumber = lineNumber;
        this.originalGateName = gateType + "(@)";
        this.currentValue = 0.0; // Default initial value
        this.isFixed = false;
    }
    
    /**
     * Create a parameterized gate with fixed value.
     * 
     * @param gateType Type of gate
     * @param controls Control qubit indices
     * @param targets Target qubit indices
     * @param parameterIndex Index of this parameter
     * @param fixedValue Fixed value for this parameter
     * @param lineNumber Line number
     */
    public ParameterizedGate(String gateType, int[] controls, int[] targets, 
                         int parameterIndex, double fixedValue, int lineNumber) {
        this(gateType, controls, targets, parameterIndex, lineNumber);
        this.currentValue = fixedValue;
        this.isFixed = true;
        this.originalGateName = gateType + "(" + fixedValue + ")";
    }
    
    /**
     * Extract parameterized gate from a GateOperation.
     * 
     * @param op The GateOperation to analyze
     * @param paramIndex The parameter index to assign
     * @return ParameterizedGate instance or null if not parameterized
     */
    public static ParameterizedGate fromGateOperation(GateOperation op, int paramIndex) {
        String gateName = op.getGateName();
        
        // Check if gate contains @ parameter
        if (!gateName.contains("@")) {
            return null;
        }
        
        // Extract gate type (before @)
        String gateType = extractGateType(gateName);
        
        // Check if it's a parameterized gate (not a fixed value)
        if (isParameterizedGate(gateName)) {
            return new ParameterizedGate(gateType, op.getControlQubits(), 
                                     op.getTargetQubits(), paramIndex, op.getLineNumber());
        } else {
            // Fixed value parameter like Rx(1.5) - treat as non-parameterized
            return null;
        }
    }
    
    /**
     * Get the gate type (Rx, Ry, Rz, Ph, RPh).
     */
    public String getGateType() {
        return gateType;
    }
    
    /**
     * Get control qubit indices.
     */
    public int[] getControls() {
        return controls.clone();
    }
    
    /**
     * Get target qubit indices.
     */
    public int[] getTargets() {
        return targets.clone();
    }
    
    /**
     * Get the parameter index for this gate.
     */
    public int getParameterIndex() {
        return parameterIndex;
    }
    
    /**
     * Get the current parameter value.
     */
    public double getCurrentValue() {
        return currentValue;
    }
    
    /**
     * Set the current parameter value.
     */
    public void setCurrentValue(double value) {
        if (!isFixed) {
            this.currentValue = value;
        }
    }
    
    /**
     * Check if this parameter is fixed (not trainable).
     */
    public boolean isFixed() {
        return isFixed;
    }
    
    /**
     * Get the line number where this gate was defined.
     */
    public int getLineNumber() {
        return lineNumber;
    }
    
    /**
     * Get the original gate name string.
     */
    public String getOriginalGateName() {
        return originalGateName;
    }
    
    /**
     * Create a GateOperation with current parameter value substituted.
     * 
     * @return GateOperation with parameter value
     */
    public GateOperation toGateOperation() {
        String gateNameWithParam = gateType + "(" + String.format("%.6f", currentValue) + ")";
        return new GateOperation(gateNameWithParam, formatQubits(controls), 
                               formatQubits(targets), lineNumber);
    }
    
    /**
     * Create a GateOperation with specific parameter value.
     * 
     * @param parameterValue The parameter value to use
     * @return GateOperation with specified parameter value
     */
    public GateOperation toGateOperation(double parameterValue) {
        String gateNameWithParam = gateType + "(" + String.format("%.6f", parameterValue) + ")";
        return new GateOperation(gateNameWithParam, formatQubits(controls), 
                               formatQubits(targets), lineNumber);
    }
    
    /**
     * Check if this gate is a valid parameterized gate type.
     */
    public boolean isValidParameterizedGate() {
        return gateType.equalsIgnoreCase("Rx") || gateType.equalsIgnoreCase("Ry") || 
               gateType.equalsIgnoreCase("Rz") || gateType.equalsIgnoreCase("Ph") || 
               gateType.equalsIgnoreCase("RPh");
    }
    
    /**
     * Get the maximum qubit index used by this gate.
     */
    public int getMaxQubitIndex() {
        int maxIndex = -1;
        
        for (int control : controls) {
            maxIndex = Math.max(maxIndex, control);
        }
        
        for (int target : targets) {
            maxIndex = Math.max(maxIndex, target);
        }
        
        return maxIndex;
    }
    
    /**
     * Get a string representation of this gate.
     */
    @Override
    public String toString() {
        if (isFixed) {
            return String.format("L%d: %s(%s) C%s T%s [fixed]", 
                              lineNumber, gateType, String.format("%.6f", currentValue),
                              formatQubits(controls), formatQubits(targets));
        } else {
            return String.format("L%d: %s(@%d) C%s T%s", 
                              lineNumber, gateType, parameterIndex,
                              formatQubits(controls), formatQubits(targets));
        }
    }
    
    /**
     * Extract gate type from gate name with parameter.
     */
    private static String extractGateType(String gateName) {
        int atIndex = gateName.indexOf('@');
        if (atIndex == -1) {
            // No @ symbol, extract before first parenthesis
            int parenIndex = gateName.indexOf('(');
            return parenIndex == -1 ? gateName : gateName.substring(0, parenIndex);
        }
        
        // Extract before @
        int parenIndex = gateName.indexOf('(');
        return parenIndex == -1 ? gateName.substring(0, atIndex) 
                              : gateName.substring(0, Math.min(atIndex, parenIndex));
    }
    
    /**
     * Check if gate name represents a parameterized gate.
     */
    private static boolean isParameterizedGate(String gateName) {
        // Rx(@), Rz(@), Rx(@1.5), Rz(@pi/4), Rx(@pi/2), etc. are parameterized
        // Rx(1.5), Rz(pi/4) are not parameterized
        // Enhanced pattern to handle complex @ expressions with mathematical operations
        return gateName.matches("^[A-Za-z]+\\s*\\(\\s*@(?:[a-zA-Z0-9\\s*/+*()-.]*)?\\s*\\)$");
    }
    
    /**
     * Format qubit indices as string.
     */
    private String formatQubits(int[] qubits) {
        if (qubits.length == 0) {
            return "[]";
        }
        
        StringBuilder sb = new StringBuilder();
        sb.append("[");
        for (int i = 0; i < qubits.length; i++) {
            if (i > 0) sb.append(",");
            sb.append(qubits[i]);
        }
        sb.append("]");
        return sb.toString();
    }
}