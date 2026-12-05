package CLIQ.VQE.Utils;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Utility class for calculating range expansions and resolving parameter dependencies.
 * Used by VQE parameter counting to estimate expansion sizes without full parsing.
 */
public class RangeExpansionCalculator {
    
    // Pattern to match range expressions
    private static final Pattern RANGE_PATTERN = Pattern.compile("range\\(([^)]+)\\)");
    
    // Pattern to match integer values
    private static final Pattern INTEGER_PATTERN = Pattern.compile("^-?\\d+$");
    
    /**
     * Calculates the expansion size of a range expression.
     * 
     * @param rangeExpr The range expression (e.g., "range(5)", "range(1,4)", "range(1,5,2)")
     * @param definitions DEFINE values to resolve
     * @return Number of elements the range expands to
     * @throws IllegalArgumentException if range expression is invalid
     */
    public static int calculateExpansionSize(String rangeExpr, Map<String, String> definitions) {
        if (rangeExpr == null || rangeExpr.trim().isEmpty()) {
            return 0;
        }
        
        // First resolve any DEFINEs in the range expression
        String resolvedExpr = resolveDefinitions(rangeExpr, definitions);
        
        Matcher matcher = RANGE_PATTERN.matcher(resolvedExpr);
        if (!matcher.matches()) {
            // Not a range expression
            if (isInteger(resolvedExpr)) {
                return 1; // Single value
            }
            return 0; // Can't determine
        }
        
        String inside = matcher.group(1).trim();
        if (inside.isEmpty()) {
            throw new IllegalArgumentException("Empty range() expression");
        }
        
        String[] parts = inside.split(",");
        int start, end, step;
        
        try {
            if (parts.length == 1) {
                // range(n) -> range(0, n, 1)
                start = 0;
                end = resolveToInteger(parts[0].trim(), definitions);
                step = 1;
            } else if (parts.length == 2) {
                // range(start, end) -> range(start, end, 1)
                start = resolveToInteger(parts[0].trim(), definitions);
                end = resolveToInteger(parts[1].trim(), definitions);
                step = 1;
            } else if (parts.length == 3) {
                // range(start, end, step)
                start = resolveToInteger(parts[0].trim(), definitions);
                end = resolveToInteger(parts[1].trim(), definitions);
                step = resolveToInteger(parts[2].trim(), definitions);
                if (step == 0) {
                    throw new IllegalArgumentException("range() step cannot be 0");
                }
            } else {
                throw new IllegalArgumentException("Invalid range() expression: " + rangeExpr);
            }
            
            return calculateRangeSize(start, end, step);
            
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException("Invalid number in range expression: " + rangeExpr, e);
        }
    }
    
    /**
     * Calculates the size of a range with given start, end, and step.
     */
    private static int calculateRangeSize(int start, int end, int step) {
        if (step > 0) {
            if (start >= end) {
                return 0; // Empty range
            }
            return (end - start + step - 1) / step;
        } else {
            if (start <= end) {
                return 0; // Empty range
            }
            return (start - end - step - 1) / (-step);
        }
    }
    
    /**
     * Resolves a string to an integer, handling DEFINEs and arithmetic expressions.
     */
    private static int resolveToInteger(String value, Map<String, String> definitions) {
        String resolved = resolveDefinitions(value, definitions);
        
        // Simple arithmetic evaluation (only support basic operations for now)
        resolved = evaluateSimpleArithmetic(resolved, definitions);
        
        if (!isInteger(resolved)) {
            throw new IllegalArgumentException("Cannot resolve to integer: " + value + " -> " + resolved);
        }
        
        return Integer.parseInt(resolved);
    }
    
    /**
     * Resolves DEFINEs in a string.
     */
    private static String resolveDefinitions(String expr, Map<String, String> definitions) {
        String result = expr;
        
        // Fixed-point resolution to handle nested DEFINEs (max 10 iterations)
        for (int iter = 0; iter < 10; iter++) {
            String oldResult = result;
            
            for (Map.Entry<String, String> entry : definitions.entrySet()) {
                String key = entry.getKey();
                String value = entry.getValue();
                
                // Word boundary replacement to avoid partial matches
                result = result.replaceAll("\\b" + Pattern.quote(key) + "\\b", value);
            }
            
            // Break if no changes
            if (result.equals(oldResult)) {
                break;
            }
        }
        
        return result;
    }
    
    /**
     * Evaluates simple arithmetic expressions (addition, subtraction, multiplication, division).
     */
    private static String evaluateSimpleArithmetic(String expr, Map<String, String> definitions) {
        // Only support very basic arithmetic for now
        // This can be expanded later if needed
        
        // Handle parentheses expressions (simple ones)
        while (expr.contains("(")) {
            int open = expr.lastIndexOf('(');
            int close = expr.indexOf(')', open);
            
            if (close == -1) {
                break; // Unmatched parentheses
            }
            
            String inner = expr.substring(open + 1, close);
            String innerResult = evaluateSimpleArithmetic(inner, definitions);
            expr = expr.substring(0, open) + innerResult + expr.substring(close + 1);
        }
        
        // Handle multiplication and division first
        String[] mulDivParts = expr.split("[*/]");
        if (mulDivParts.length > 1) {
            try {
                double result = Double.parseDouble(mulDivParts[0].trim());
                for (int i = 1; i < mulDivParts.length; i++) {
                    String part = mulDivParts[i].trim();
                    if (expr.charAt(expr.indexOf(part) - 1) == '*') {
                        result *= Double.parseDouble(part);
                    } else {
                        result /= Double.parseDouble(part);
                    }
                }
                return String.valueOf((int) Math.round(result));
            } catch (NumberFormatException e) {
                return expr; // Return original if evaluation fails
            }
        }
        
        // Handle addition and subtraction
        String[] addSubParts = expr.split("[+-]");
        if (addSubParts.length > 1) {
            try {
                int result = Integer.parseInt(addSubParts[0].trim());
                for (int i = 1; i < addSubParts.length; i++) {
                    String part = addSubParts[i].trim();
                    int idx = expr.indexOf(part);
                    char op = expr.charAt(idx - 1);
                    
                    if (op == '+') {
                        result += Integer.parseInt(part);
                    } else {
                        result -= Integer.parseInt(part);
                    }
                }
                return String.valueOf(result);
            } catch (NumberFormatException e) {
                return expr; // Return original if evaluation fails
            }
        }
        
        return expr;
    }
    
    /**
     * Checks if a string represents an integer.
     */
    private static boolean isInteger(String str) {
        return INTEGER_PATTERN.matcher(str.trim()).matches();
    }
    
    /**
     * Extracts all range expressions from a target specification.
     * 
     * @param targetSpec Target specification (e.g., "[range(5), 3, range(1,4)]")
     * @return List of range expressions found
     */
    public static List<String> extractRangeExpressions(String targetSpec) {
        List<String> ranges = new ArrayList<>();
        Matcher matcher = RANGE_PATTERN.matcher(targetSpec);
        
        while (matcher.find()) {
            ranges.add(matcher.group());
        }
        
        return ranges;
    }
    
    /**
     * Calculates total expansion size for a target specification.
     * 
     * @param targetSpec Target specification string
     * @param definitions DEFINE values
     * @return Total expansion size
     */
    public static int calculateTargetExpansionSize(String targetSpec, Map<String, String> definitions) {
        if (targetSpec == null || targetSpec.trim().isEmpty()) {
            return 0;
        }
        
        List<String> ranges = extractRangeExpressions(targetSpec);
        
        if (ranges.isEmpty()) {
            // No ranges, just count individual targets
            String[] targets = targetSpec.split(",");
            int count = 0;
            for (String target : targets) {
                String clean = target.trim();
                if (!clean.isEmpty() && !clean.equals("[]")) {
                    count++;
                }
            }
            return count;
        }
        
        // For now, assume ranges are the primary expansion mechanism
        // This can be made more sophisticated later
        int total = 0;
        for (String range : ranges) {
            total += calculateExpansionSize(range, definitions);
        }
        
        return total;
    }
    
    /**
     * Creates a test suite for range expansion functionality.
     */
    public static void main(String[] args) {
        System.out.println("=== Range Expansion Calculator Test ===\n");
        
        Map<String, String> definitions = new HashMap<>();
        definitions.put("N", "5");
        definitions.put("START", "1");
        definitions.put("END", "4");
        
        // Test cases
        String[] testCases = {
            "range(5)",
            "range(1,4)", 
            "range(1,5,2)",
            "range(N)",
            "range(START, END)",
            "range(0, N-1)",
            "3", // Single value
            "range(1,1)", // Empty range
            "range(5,0,-1)" // Reverse range
        };
        
        for (String testCase : testCases) {
            try {
                int size = calculateExpansionSize(testCase, definitions);
                System.out.println(testCase + " -> " + size + " elements");
            } catch (Exception e) {
                System.out.println(testCase + " -> ERROR: " + e.getMessage());
            }
        }
        
        System.out.println("\n=== Target Expansion Test ===\n");
        
        String[] targetTests = {
            "[range(5)]",
            "[range(1,4)]", 
            "[0,1,2]",
            "[range(3), 5, range(2)]",
            "[range(N)]"
        };
        
        for (String targetTest : targetTests) {
            try {
                int size = calculateTargetExpansionSize(targetTest, definitions);
                System.out.println(targetTest + " -> " + size + " targets");
            } catch (Exception e) {
                System.out.println(targetTest + " -> ERROR: " + e.getMessage());
            }
        }
    }
}