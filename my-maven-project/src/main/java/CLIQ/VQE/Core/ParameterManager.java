package CLIQ.VQE.Core;

import CLIQ.CLI.GateOperation;
import CLIQ.CLI.CliqParser;
import CLIQ.CLI.Circuit;
import CLIQ.VQE.Utils.RangeExpansionCalculator;
import CLIQ.VQE.Validation.VQEValidator;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.HashMap;
import java.util.stream.Collectors;

/**
 * Manages parameter extraction, numbering, and substitution for VQE circuits.
 * Automatically numbers parameters and handles substitution with optimized values.
 * Uses CliqParser to correctly handle loops and macros.
 */
public class ParameterManager {
    
    private final String circuitTemplate;
    private final double[] initialParameters;
    private List<GateOperation> cachedOperations;
    
    /**
     * Create ParameterManager from circuit template string.
     * 
     * @param circuitTemplate Circuit template containing @ symbols
     */
    public ParameterManager(String circuitTemplate) {
        this(circuitTemplate, "zeros");
    }

    /**
     * Create ParameterManager from circuit template string with specific initialization.
     * 
     * @param circuitTemplate Circuit template containing @ symbols
     * @param initializationType Type of initialization ("zeros", "random", "uniform")
     */
    public ParameterManager(String circuitTemplate, String initializationType) {
        // Validate circuit for VQE compatibility
        VQEValidator.ValidationResult validation = VQEValidator.validateForVQE(circuitTemplate);
        if (!validation.isValid()) {
            System.err.println("VQE Validation Failed:");
            for (String error : validation.getErrors()) {
                System.err.println("  " + error);
            }
            System.err.println("VQE circuits cannot contain 'if', 'while', or 'MEASURE' statements.");
            System.err.println("Use 'for' loops instead and remove measurements for VQE optimization.");
        }
        
        for (String warning : validation.getWarnings()) {
            System.out.println("Warning: " + warning);
        }
        
        this.circuitTemplate = circuitTemplate;
        this.initialParameters = extractInitialParameters(circuitTemplate, initializationType);
    }
    
    /**
     * Create VQE-compatible ParameterManager with validation.
     * Automatically validates and rejects incompatible circuits.
     * 
     * @param circuitTemplate Circuit template containing @ symbols
     * @param initializationType Type of initialization ("zeros", "random", "uniform")
     * @return ParameterManager with VQE validation
     */
    public static ParameterManager createVQECompatible(String circuitTemplate, String initializationType) {
        // Validate first
        VQEValidator.ValidationResult validation = VQEValidator.validateForVQE(circuitTemplate);
        
        if (!validation.isValid()) {
            throw new IllegalArgumentException("Circuit is not VQE-compatible:\n" + 
                String.join("\n", validation.getErrors()));
        }
        
        // Create with VQE-compatible circuit
        List<String> circuitLines = java.util.Arrays.asList(circuitTemplate.split("\n"));
        List<String> compatibleLines = VQEValidator.makeVQECompatible(circuitLines);
        String compatibleCircuit = String.join("\n", compatibleLines);
        
        // Warn about modifications
        if (validation.hasWarnings()) {
            System.out.println("VQE Warnings:");
            for (String warning : validation.getWarnings()) {
                System.out.println("  " + warning);
            }
        }
        
        return new ParameterManager(compatibleCircuit, initializationType);
    }
    
    /**
     * Get initial parameters extracted from circuit template.
     * 
     * @return Initial parameter array
     */
    public double[] getInitialParameters() {
        return initialParameters.clone();
    }
    
    /**
     * Get circuit template.
     * 
     * @return Original circuit template
     */
    public String getCircuitTemplate() {
        return circuitTemplate;
    }
    

    
    /**
     * Get the number of parameters in this circuit.
     * 
     * @return Number of parameters
     */
    public int getParameterCount() {
        return initialParameters.length;
    }
    
    /**
     * Substitute parameters into circuit template.
     * 
     * @param parameters Parameter values to substitute
     * @return Circuit with parameters substituted
     */
    public String substituteParameters(double[] parameters) {
        ensureOperationsParsed();
        
        List<GateOperation> substitutedOps = substituteParameters(cachedOperations, parameters);
        return reconstructCircuit(substitutedOps);
    }
    
    /**
     * Ensure that the circuit operations are parsed and cached.
     */
    private void ensureOperationsParsed() {
        if (cachedOperations == null) {
            try {
                List<String> lines = Arrays.asList(circuitTemplate.split("\n"));
                CliqParser parser = new CliqParser(lines, true);
                Circuit circuit = parser.parse();
                cachedOperations = circuit.getOperations();
            } catch (Exception e) {
                System.err.println("Error parsing circuit template: " + e.getMessage());
                e.printStackTrace();
                // Fallback to empty list if parsing fails
                cachedOperations = new ArrayList<>();
            }
        }
    }
    
    /**
     * Reconstruct circuit string from operations.
     */
    private String reconstructCircuit(List<GateOperation> operations) {
        StringBuilder sb = new StringBuilder();
        for (GateOperation op : operations) {
            // Reconstruct the line from the operation
            // We need to handle different types of operations
            if (op.isMeasurement()) {
                sb.append("MEASURE ").append(op.getTargetsString());
            } else if (op.isBreak()) {
                sb.append("BREAK");
            } else if (op.isContinue()) {
                sb.append("CONTINUE");
            } else if (op.isInfo()) {
                // Skip info operations in reconstruction
                continue;
            } else {
                sb.append(op.getGateName())
                  .append(" ")
                  .append(op.getControls())
                  .append(" ")
                  .append(op.getTargetsString());
            }
            sb.append("\n");
        }
        return sb.toString();
    }
    
    /**
     * Result of parameter extraction from circuit operations.
     */
    public static class ParameterizationResult {
        private final List<ParameterizedGate> parameterizedGates;
        private final List<GateOperation> nonParameterizedGates;
        private final int numParameters;
        
        public ParameterizationResult(List<ParameterizedGate> parameterizedGates,
                                 List<GateOperation> nonParameterizedGates,
                                 int numParameters) {
            this.parameterizedGates = List.copyOf(parameterizedGates);
            this.nonParameterizedGates = List.copyOf(nonParameterizedGates);
            this.numParameters = numParameters;
        }
        
        public List<ParameterizedGate> getParameterizedGates() { return parameterizedGates; }
        public List<GateOperation> getNonParameterizedGates() { return nonParameterizedGates; }
        public int getNumParameters() { return numParameters; }
    }
    
    /**
     * Extract parameterized gates from circuit operations.
     * Automatically numbers parameters from left to right.
     * 
     * @param operations List of GateOperation instances
     * @return ParameterizationResult with extracted information
     */
    public static ParameterizationResult extractParameters(List<GateOperation> operations) {
        List<ParameterizedGate> parameterizedGates = new ArrayList<>();
        List<GateOperation> nonParameterizedGates = new ArrayList<>();
        int paramIndex = 0;
        
        for (GateOperation op : operations) {
            ParameterizedGate paramGate = ParameterizedGate.fromGateOperation(op, paramIndex);
            
            if (paramGate != null) {
                if (paramGate.isValidParameterizedGate()) {
                    // Check if the gate has multiple targets (broadcasting)
                    int[] targets = op.getTargetQubits();
                    if (targets.length > 1) {
                        // Expand into multiple single-target parameterized gates
                        for (int target : targets) {
                            ParameterizedGate singleTargetGate = new ParameterizedGate(
                                paramGate.getGateType(),
                                paramGate.getControls(),
                                new int[]{target},
                                paramIndex,
                                paramGate.getLineNumber()
                            );
                            parameterizedGates.add(singleTargetGate);
                            paramIndex++;
                        }
                    } else {
                        // Single target, treat as usual
                        parameterizedGates.add(paramGate);
                        paramIndex++;
                    }
                } else {
                    // Not a valid parameterized gate (e.g. no @ symbol), treat as normal gate
                    nonParameterizedGates.add(op);
                }
            } else {
                nonParameterizedGates.add(op);
            }
        }
        
        return new ParameterizationResult(parameterizedGates, nonParameterizedGates, paramIndex);
    }
    
    /**
     * Substitute optimized parameters into circuit operations.
     * 
     * @param originalOps Original circuit operations
     * @param optimizedParams Optimized parameter values
     * @return List of GateOperation with parameters substituted
     */
    public static List<GateOperation> substituteParameters(
            List<GateOperation> originalOps, double[] optimizedParams) {
        
        List<GateOperation> substitutedOps = new ArrayList<>();
        int paramIndex = 0;
        
        for (GateOperation op : originalOps) {
            if (hasParameterMarker(op.getGateName())) {
                // Extract gate type and create new gate with parameter value
                String gateType = extractGateType(op.getGateName());
                
                // Only substitute if it matches a valid parameterized gate type
                if (isValidParameterizedGateType(gateType)) {
                    int[] targets = op.getTargetQubits();
                    
                    if (targets.length > 1) {
                        // Handle expanded gates
                        for (int target : targets) {
                            if (paramIndex >= optimizedParams.length) {
                                throw new IllegalArgumentException("Not enough parameter values. " +
                                                           "Expected " + optimizedParams.length + 
                                                           ", but need at least " + (paramIndex + 1));
                            }
                            
                            double paramValue = optimizedParams[paramIndex];
                            String newGateName = gateType + "(" + String.format("%.6f", paramValue) + ")";
                            
                            // Construct new single-target operation
                            GateOperation newOp = new GateOperation(
                                newGateName, op.getControls(), "[" + target + "]", op.getLineNumber());
                            substitutedOps.add(newOp);
                            
                            paramIndex++;
                        }
                    } else {
                        // Single target
                        if (paramIndex >= optimizedParams.length) {
                            throw new IllegalArgumentException("Not enough parameter values. " +
                                                       "Expected " + optimizedParams.length + 
                                                       ", but need at least " + (paramIndex + 1));
                        }
                        
                        double paramValue = optimizedParams[paramIndex];
                        String newGateName = gateType + "(" + String.format("%.6f", paramValue) + ")";
                        
                        GateOperation newOp = new GateOperation(
                            newGateName, op.getControls(), op.getTargetsString(), op.getLineNumber());
                        substitutedOps.add(newOp);
                        
                        paramIndex++;
                    }
                } else {
                     // Has @ but not a valid type (e.g. CRX(@)), keep as is
                     substitutedOps.add(op);
                }
            } else {
                // Non-parameterized gate, keep as-is
                substitutedOps.add(op);
            }
        }
        
        return substitutedOps;
    }

    /**
     * Check if the gate type is valid for parameterization.
     * Matches ParameterizedGate.isValidParameterizedGate().
     */
    private static boolean isValidParameterizedGateType(String gateType) {
        return gateType.equalsIgnoreCase("Rx") || gateType.equalsIgnoreCase("Ry") || 
               gateType.equalsIgnoreCase("Rz") || gateType.equalsIgnoreCase("Ph") || 
               gateType.equalsIgnoreCase("RPh");
    }
    
    /**
     * Extract initial parameters from circuit template by counting @ symbols.
     * 
     * @param circuitTemplate Circuit template string containing @ symbols
     * @return Array of initial parameter values
     */
    public static double[] extractInitialParameters(String circuitTemplate) {
        return extractInitialParameters(circuitTemplate, "zeros");
    }

    /**
     * Extract initial parameters from circuit template by parsing and expanding it.
     * 
     * @param circuitTemplate Circuit template string containing @ symbols
     * @param initializationType Type of initialization ("zeros", "random", "uniform")
     * @return Array of initial parameter values
     */
    public static double[] extractInitialParameters(String circuitTemplate, String initializationType) {
        try {
            // Parse and expand the circuit
            List<String> lines = Arrays.asList(circuitTemplate.split("\n"));
            CliqParser parser = new CliqParser(lines, true);
            Circuit circuit = parser.parse();
            
            // Extract parameters from the expanded operations
            ParameterizationResult result = extractParameters(circuit.getOperations());
            
            return createInitialParameters(result.getNumParameters(), initializationType);
            
        } catch (Exception e) {
            System.err.println("Error parsing circuit for parameter extraction: " + e.getMessage());
            e.printStackTrace();
            return new double[0];
        }
    }
    
    /**
     * Create initial parameter values.
     * 
     * @param numParameters Number of parameters
     * @param initializationType Type of initialization ("zeros", "random", "uniform")
     * @return Array of initial parameter values
     */
    public static double[] createInitialParameters(int numParameters, String initializationType) {
        double[] params = new double[numParameters];
        
        switch (initializationType.toLowerCase()) {
            case "zeros":
                // All parameters start at 0
                Arrays.fill(params, 0.0);
                break;
                
            case "random":
                // Random values between 0 and 2π
                java.util.Random random = new java.util.Random(CLIQ.VQE.Utils.VQEConstants.RANDOM_SEED);
                for (int i = 0; i < numParameters; i++) {
                    params[i] = random.nextDouble() * 2 * Math.PI;
                }
                break;
                
            case "uniform":
                // Uniform values spaced between 0 and π
                for (int i = 0; i < numParameters; i++) {
                    params[i] = (i + 1) * Math.PI / (numParameters + 1);
                }
                break;
                
            default:
                // Default to zeros
                Arrays.fill(params, 0.0);
                break;
        }
        
        return params;
    }
    
    /**
     * Validate parameter values.
     * 
     * @param parameters Parameter values to validate
     * @return true if valid, false otherwise
     */
    public static boolean validateParameters(double[] parameters) {
        if (parameters == null) return false;
        
        for (double param : parameters) {
            if (Double.isNaN(param) || Double.isInfinite(param)) {
                return false;
            }
        }
        
        return true;
    }
    
    /**
     * Get parameter bounds for different gate types.
     * 
     * @param gateType Type of gate
     * @return Array of [min, max] bounds
     */
    public static double[] getParameterBounds(String gateType) {
        switch (gateType.toLowerCase()) {
            case "rx":
            case "ry":
            case "rz":
                // Rotation gates: [0, 2π]
                return new double[]{0.0, 2.0 * Math.PI};
                
            case "ph":
            case "rph":
                // Phase gates: [0, 2π]
                return new double[]{0.0, 2.0 * Math.PI};
                
            default:
                // Default bounds
                return new double[]{-Math.PI, Math.PI};
        }
    }
    
    /**
     * Check if a gate name contains parameter markers.
     */
    private static boolean hasParameterMarker(String gateName) {
        return gateName != null && gateName.contains("@");
    }
    
    /**
     * Extract gate type from gate name with parameter.
     */
    private static String extractGateType(String gateName) {
        if (gateName == null) return "";
        
        // Find the gate type before the parenthesis
        int parenIndex = gateName.indexOf('(');
        if (parenIndex == -1) {
            return gateName.trim();
        }
        
        return gateName.substring(0, parenIndex).trim();
    }
    
    /**
     * Get parameter information summary.
     */
    public static String getParameterSummary(List<ParameterizedGate> parameterizedGates) {
        if (parameterizedGates.isEmpty()) {
            return "No parameters found";
        }
        
        StringBuilder sb = new StringBuilder();
        sb.append("Parameters found: ").append(parameterizedGates.size()).append("\n");
        
        // Count by gate type
        java.util.Map<String, Integer> gateCounts = new java.util.HashMap<>();
        for (ParameterizedGate gate : parameterizedGates) {
            String type = gate.getGateType();
            gateCounts.put(type, gateCounts.getOrDefault(type, 0) + 1);
        }
        
        for (java.util.Map.Entry<String, Integer> entry : gateCounts.entrySet()) {
            sb.append("  ").append(entry.getKey()).append(": ").append(entry.getValue()).append("\n");
        }
        
        return sb.toString();
    }
    
    /**
     * Create parameter bounds for all parameters.
     * 
     * @param parameterizedGates List of parameterized gates
     * @return Array of [min, max] bounds for each parameter
     */
    public static double[][] getParameterBounds(List<ParameterizedGate> parameterizedGates) {
        double[][] bounds = new double[parameterizedGates.size()][2];
        
        for (int i = 0; i < parameterizedGates.size(); i++) {
            String gateType = parameterizedGates.get(i).getGateType();
            bounds[i] = getParameterBounds(gateType);
        }
        
        return bounds;
    }
    
    /**
     * Estimates parameter count from circuit template without full parsing.
     * Uses RangeExpansionCalculator to handle range expressions and DEFINEs.
     * 
     * @param circuitTemplate Circuit template string
     * @param definitions DEFINE values for resolution
     * @return Estimated parameter count
     */
    public static int estimateParameterCount(String circuitTemplate, Map<String, String> definitions) {
        if (circuitTemplate == null || circuitTemplate.trim().isEmpty()) {
            return 0;
        }
        
        int totalParams = 0;
        String[] lines = circuitTemplate.split("\n");
        
        for (String line : lines) {
            String trimmed = line.trim();
            
            // Skip comments and empty lines
            if (trimmed.isEmpty() || trimmed.startsWith("#")) {
                continue;
            }
            
            // Check for parameterized gates
            if (trimmed.contains("@")) {
                // Extract gate type
                String[] parts = trimmed.split("\\s+");
                if (parts.length > 0) {
                    String gateType = parts[0];
                    if (isValidParameterizedGateType(gateType.replaceAll("\\(.*", ""))) {
                        // Extract target specification
                        String targetSpec = extractTargetSpec(line);
                        if (!targetSpec.isEmpty()) {
                            // Calculate expansion size using RangeExpansionCalculator
                            int expansionSize = RangeExpansionCalculator.calculateTargetExpansionSize(
                                targetSpec, definitions != null ? definitions : new HashMap<>()
                            );
                            totalParams += expansionSize;
                        }
                    }
                }
            }
            
            // Handle for loops (simplified estimation)
            if (trimmed.toLowerCase().startsWith("for ")) {
                int loopParams = estimateForLoopParameterCount(line, lines, definitions);
                totalParams += loopParams;
            }
        }
        
        return totalParams;
    }
    
    /**
     * Estimates parameter count for a for loop.
     */
    private static int estimateForLoopParameterCount(String loopLine, String[] allLines, Map<String, String> definitions) {
        try {
            // Extract loop specification (everything after "for " and before ":")
            int colonIndex = loopLine.indexOf(':');
            if (colonIndex == -1) {
                return 0;
            }
            
            String loopSpec = loopLine.substring(4, colonIndex).trim(); // After "for "
            
            // Find loop body
            List<String> bodyLines = new ArrayList<>();
            int indentLevel = 1;
            int loopStartIndex = -1;
            
            // Find the loop line index
            for (int i = 0; i < allLines.length; i++) {
                if (allLines[i].trim().equals(loopLine.trim())) {
                    loopStartIndex = i;
                    break;
                }
            }
            
            if (loopStartIndex == -1) {
                return 0;
            }
            
            // Extract body lines until matching "end"
            for (int i = loopStartIndex + 1; i < allLines.length; i++) {
                String bodyLine = allLines[i].trim();
                
                if (bodyLine.equals("end") || bodyLine.equals("END")) {
                    indentLevel--;
                    if (indentLevel == 0) {
                        break;
                    }
                } else if (bodyLine.toLowerCase().startsWith("for ")) {
                    indentLevel++;
                }
                
                if (indentLevel > 0) {
                    bodyLines.add(bodyLine);
                }
            }
            
            // Calculate iteration count
            int iterationCount = calculateIterationCount(loopSpec, definitions);
            
            // Count parameters in one iteration
            int paramsPerIteration = 0;
            for (String bodyLine : bodyLines) {
                if (bodyLine.contains("@")) {
                    String targetSpec = extractTargetSpec(bodyLine);
                    if (!targetSpec.isEmpty()) {
                        int expansionSize = RangeExpansionCalculator.calculateTargetExpansionSize(
                            targetSpec, definitions != null ? definitions : new HashMap<>()
                        );
                        paramsPerIteration += expansionSize;
                    }
                }
            }
            
            return iterationCount * paramsPerIteration;
            
        } catch (Exception e) {
            return 0; // Conservative fallback
        }
    }
    
    /**
     * Calculates iteration count for a for loop specification.
     */
    private static int calculateIterationCount(String loopSpec, Map<String, String> definitions) {
        // Extract the part in brackets
        int bracketStart = loopSpec.indexOf('[');
        int bracketEnd = loopSpec.indexOf(']', bracketStart);
        
        if (bracketStart == -1 || bracketEnd == -1) {
            return 1; // Default to 1 iteration
        }
        
        String iterableSpec = loopSpec.substring(bracketStart + 1, bracketEnd).trim();
        
        try {
            return RangeExpansionCalculator.calculateExpansionSize(iterableSpec, definitions);
        } catch (Exception e) {
            return 1; // Conservative fallback
        }
    }
    
    /**
     * Extracts target specification from a circuit line.
     */
    private static String extractTargetSpec(String line) {
        // Look for content in brackets [ ... ]
        int bracketStart = line.indexOf('[');
        int bracketEnd = line.lastIndexOf(']');
        
        if (bracketStart == -1 || bracketEnd == -1 || bracketEnd <= bracketStart) {
            return "";
        }
        
        return line.substring(bracketStart, bracketEnd + 1);
    }
}