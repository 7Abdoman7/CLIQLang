package CLIQ.VQE.Validation;

import java.util.List;
import java.util.ArrayList;
import java.util.regex.Pattern;

/**
 * Validates circuits for VQE mode compatibility.
 * Prevents use of constructs that would interfere with parameter optimization.
 */
public class VQEValidator {
    
    // Patterns for disallowed constructs in VQE mode
    private static final Pattern IF_PATTERN = Pattern.compile("^\\s*if\\s+", Pattern.CASE_INSENSITIVE);
    private static final Pattern WHILE_PATTERN = Pattern.compile("^\\s*while\\s+", Pattern.CASE_INSENSITIVE);
    private static final Pattern MEASURE_PATTERN = Pattern.compile("^\\s*(MEASURE|measure)\\s+", Pattern.CASE_INSENSITIVE);
    
    /**
     * Result of VQE validation.
     */
    public static class ValidationResult {
        private final boolean isValid;
        private final List<String> errors;
        private final List<String> warnings;
        
        public ValidationResult(boolean isValid, List<String> errors, List<String> warnings) {
            this.isValid = isValid;
            this.errors = new ArrayList<>(errors);
            this.warnings = new ArrayList<>(warnings);
        }
        
        public boolean isValid() { return isValid; }
        public List<String> getErrors() { return new ArrayList<>(errors); }
        public List<String> getWarnings() { return new ArrayList<>(warnings); }
        
        public boolean hasErrors() { return !errors.isEmpty(); }
        public boolean hasWarnings() { return !warnings.isEmpty(); }
    }
    
    /**
     * Validates a circuit for VQE mode compatibility.
     * 
     * @param circuitLines Circuit lines to validate
     * @return ValidationResult with errors and warnings
     */
    public static ValidationResult validateForVQE(List<String> circuitLines) {
        List<String> errors = new ArrayList<>();
        List<String> warnings = new ArrayList<>();
        
        for (int i = 0; i < circuitLines.size(); i++) {
            String line = circuitLines.get(i).trim();
            
            // Skip comments and empty lines
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            
            // Check for disallowed constructs
            validateLine(line, i + 1, errors, warnings);
        }
        
        boolean isValid = errors.isEmpty();
        return new ValidationResult(isValid, errors, warnings);
    }
    
    /**
     * Validates a circuit string for VQE mode.
     * 
     * @param circuit Circuit string to validate
     * @return ValidationResult with errors and warnings
     */
    public static ValidationResult validateForVQE(String circuit) {
        if (circuit == null || circuit.trim().isEmpty()) {
            return new ValidationResult(true, new ArrayList<>(), new ArrayList<>());
        }
        
        String[] lines = circuit.split("\n");
        List<String> lineList = java.util.Arrays.asList(lines);
        return validateForVQE(lineList);
    }
    
    /**
     * Validates a single line for VQE compatibility.
     */
    private static void validateLine(String line, int lineNumber, List<String> errors, List<String> warnings) {
        // Check for conditional statements
        if (IF_PATTERN.matcher(line).find()) {
            errors.add("Line " + lineNumber + ": Conditional 'if' statements are not allowed in VQE mode. " +
                      "VQE requires deterministic parameter evolution.");
        }
        
        // Check for while loops
        if (WHILE_PATTERN.matcher(line).find()) {
            errors.add("Line " + lineNumber + ": 'while' loops are not allowed in VQE mode. " +
                      "Use 'for' loops with definite iteration counts instead.");
        }
        
        // Check for measurement operations
        if (MEASURE_PATTERN.matcher(line).find()) {
            errors.add("Line " + lineNumber + ": 'MEASURE' operations are not allowed in VQE mode. " +
                      "VQE optimization expects unitary operations only.");
        }
        
        // Check for other potential issues
        checkForPotentialIssues(line, lineNumber, warnings);
    }
    
    /**
     * Checks for potential issues that might cause problems.
     */
    private static void checkForPotentialIssues(String line, int lineNumber, List<String> warnings) {
        // Check for undefined variable references in VQE mode
        if (line.contains("$") && !line.contains("@")) {
            warnings.add("Line " + lineNumber + ": Variable references without parameters may cause issues in VQE mode. " +
                        "Consider using parameterized gates with '@' instead.");
        }
        
        // Check for complex nested structures that might be problematic
        String lowerLine = line.toLowerCase();
        if (lowerLine.contains("end") && lowerLine.length() < 5) { // Just "end", not "endfor" etc.
            // Look for potential structure issues
            warnings.add("Line " + lineNumber + ": Multiple nested structures in VQE mode may cause parameter counting issues. " +
                        "Ensure all loops are properly closed.");
        }
        
        // Check for advanced features that might not work with VQE
        if (lowerLine.contains("oracle") || lowerLine.contains("matrix")) {
            warnings.add("Line " + lineNumber + ": Advanced features like ORACLE or MATRIX operations may not be fully compatible " +
                        "with VQE parameter optimization.");
        }
    }
    
    /**
     * Creates a VQE-compatible version of a circuit by removing disallowed constructs.
     * 
     * @param circuitLines Original circuit lines
     * @return VQE-compatible circuit lines
     */
    public static List<String> makeVQECompatible(List<String> circuitLines) {
        List<String> compatibleLines = new ArrayList<>();
        
        for (String line : circuitLines) {
            String trimmed = line.trim();
            
            // Skip comments
            if (trimmed.isEmpty() || trimmed.startsWith("#")) {
                compatibleLines.add(line);
                continue;
            }
            
            // Remove disallowed constructs
            if (IF_PATTERN.matcher(trimmed).find()) {
                compatibleLines.add("# REMOVED: " + line + " (if not allowed in VQE)");
                continue;
            }
            
            if (WHILE_PATTERN.matcher(trimmed).find()) {
                compatibleLines.add("# REMOVED: " + line + " (while not allowed in VQE)");
                continue;
            }
            
            if (MEASURE_PATTERN.matcher(trimmed).find()) {
                compatibleLines.add("# REMOVED: " + line + " (MEASURE not allowed in VQE)");
                continue;
            }
            
            // Keep the line
            compatibleLines.add(line);
        }
        
        return compatibleLines;
    }
    
    /**
     * Checks if a gate is VQE-compatible.
     * 
     * @param gateName Gate name to check
     * @return True if gate is VQE-compatible
     */
    public static boolean isVQECompatibleGate(String gateName) {
        if (gateName == null) return false;
        
        String gate = gateName.toLowerCase().trim();
        
        // Core VQE gates
        switch (gate) {
            case "h":
            case "x":
            case "y":
            case "z":
            case "s":
            case "sdg":
            case "t":
            case "tdg":
            case "rx":
            case "ry":
            case "rz":
            case "ph":
            case "rph":
                return true;
                
            // Multi-qubit gates
            case "cx":
            case "cnot":
            case "swap":
            case "cz":
            case "cy":
            case "ch":
                return true;
                
            // Common parameterized gates
            default:
                return gate.contains("r") || gate.contains("ph");
        }
    }
    
    /**
     * Provides guidance on fixing VQE validation issues.
     * 
     * @param result Validation result to fix
     * @return Suggested fixes
     */
    public static List<String> suggestFixes(ValidationResult result) {
        List<String> suggestions = new ArrayList<>();
        
        if (result.hasErrors()) {
            suggestions.add("Remove all 'if', 'while', and 'MEASURE' statements for VQE mode.");
            suggestions.add("Replace conditional logic with deterministic parameterized gates.");
            suggestions.add("Replace while loops with 'for' loops using range() expressions.");
            suggestions.add("Remove measurement operations from parameter optimization sections.");
        }
        
        if (result.hasWarnings()) {
            suggestions.add("Consider simplifying nested structures for better parameter counting.");
            suggestions.add("Use parameterized gates (@) instead of variable references where possible.");
            suggestions.add("Test complex circuits with simple ones first.");
        }
        
        return suggestions;
    }
    
    /**
     * Test VQE validation functionality.
     */
    public static void main(String[] args) {
        System.out.println("=== VQE Validator Test ===\n");
        
        // Test cases
        String[] validCircuits = {
            "Rx(@) [0,1,2]",
            "for i [range(3)]:\n    Ry(@) [i]\nend",
            "H [0]\nCNOT [0] [1]"
        };
        
        String[] invalidCircuits = {
            "if condition:\n    Rx(@) [0]\nend",
            "while condition:\n    Ry(@) [0]\nend", 
            "MEASURE [0]",
            "Rx(@) [0]\nif condition:\n    Ry(@) [1]\nend",
            "for i [range(3)]:\n    MEASURE [i]\nend"
        };
        
        System.out.println("Testing Valid Circuits:");
        for (int i = 0; i < validCircuits.length; i++) {
            ValidationResult result = validateForVQE(validCircuits[i]);
            System.out.println("Circuit " + (i+1) + ": " + (result.isValid() ? "✅ VALID" : "❌ INVALID"));
            if (result.hasErrors()) {
                System.out.println("  Errors: " + result.getErrors());
            }
        }
        
        System.out.println("\nTesting Invalid Circuits:");
        for (int i = 0; i < invalidCircuits.length; i++) {
            ValidationResult result = validateForVQE(invalidCircuits[i]);
            System.out.println("Circuit " + (i+1) + ": " + (result.isValid() ? "✅ VALID" : "❌ INVALID"));
            if (result.hasErrors()) {
                System.out.println("  Errors: " + result.getErrors());
            }
        }
    }
}