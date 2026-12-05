package CLIQ.CLI;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Utility class for parsing angle expressions that can contain π and basic mathematical operations.
 * Supports expressions like: pi/4, 2*pi, pi/2, -pi/3, pi*2/3, 3.14159, etc.
 */
public class AngleParser {
    
    // Regular expression patterns for different angle formats
    private static final Pattern PI_EXPRESSION = Pattern.compile(
        "^\\s*([+-]?)\\s*(?:(\\d+(?:\\.\\d+)?)\\s*\\*\\s*)?pi(?:\\s*([*/])\\s*(\\d+(?:\\.\\d+)?))?\\s*$",
        Pattern.CASE_INSENSITIVE
    );
    
    private static final Pattern NUMERIC_ONLY = Pattern.compile(
        "^\\s*([+-]?\\d+(?:\\.\\d+)?)\\s*$"
    );
    
    private static final Pattern SIMPLE_FRACTION = Pattern.compile(
        "^\\s*([+-]?\\d+(?:\\.\\d+)?)\\s*[/]\\s*(\\d+(?:\\.\\d+)?)\\s*$"
    );
    
    private static final Pattern COMPLEX_EXPRESSION = Pattern.compile(
        "^\\s*([+-]?)\\s*(?:(\\d*(?:\\.\\d+)?)\\s*\\*\\s*)?pi\\s*\\*\\s*\\(\\s*([+-]?\\d+(?:\\.\\d+)?)\\s*\\)\\s*[/]\\s*(\\d+(?:\\.\\d+)?)\\s*$",
        Pattern.CASE_INSENSITIVE
    );
    
    private static final Pattern PI_MULTIPLY_FRACTION = Pattern.compile(
        "^\\s*([+-]?)\\s*(?:(\\d+(?:\\.\\d+)?)\\s*\\*\\s*)?pi\\s*\\*\\s*(\\d+(?:\\.\\d+)?)\\s*[/]\\s*(\\d+(?:\\.\\d+)?)\\s*$",
        Pattern.CASE_INSENSITIVE
    );
    
    /**
     * Parse an angle expression and return the value in radians
     * 
     * @param expression The angle expression string
     * @return The angle value in radians
     * @throws IllegalArgumentException if the expression cannot be parsed
     */
    public static double parseAngle(String expression) throws IllegalArgumentException {
        if (expression == null || expression.trim().isEmpty()) {
            throw new IllegalArgumentException("Empty angle expression");
        }
        
        String expr = expression.trim();
        
        // Handle @ symbols (VQE parameters) - preserve for VQE context
        // For non-VQE parsing, @ symbols should be handled by the calling code
        if (expr.equals("@") || expr.startsWith("@")) {
            throw new IllegalArgumentException("VQE parameter expressions (@) should be handled by ParameterManager, not AngleParser");
        }
        
        // Try parsing as a pure numeric value first
        Matcher numericMatcher = NUMERIC_ONLY.matcher(expr);
        if (numericMatcher.matches()) {
            try {
                return Double.parseDouble(numericMatcher.group(1));
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid numeric value: " + expr);
            }
        }
        
        // Try parsing as a simple fraction (no π)
        Matcher fractionMatcher = SIMPLE_FRACTION.matcher(expr);
        if (fractionMatcher.matches()) {
            try {
                double numerator = Double.parseDouble(fractionMatcher.group(1));
                double denominator = Double.parseDouble(fractionMatcher.group(2));
                if (denominator == 0) {
                    throw new IllegalArgumentException("Division by zero in expression: " + expr);
                }
                return numerator / denominator;
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid fraction: " + expr);
            }
        }
        
        // Try parsing complex π expressions like pi*(−9)/7
        Matcher complexMatcher = COMPLEX_EXPRESSION.matcher(expr);
        if (complexMatcher.matches()) {
            try {
                String sign = complexMatcher.group(1);
                String coefficient = complexMatcher.group(2);
                String numerator = complexMatcher.group(3);
                String denominator = complexMatcher.group(4);
                
                double result = 3.14159265;
                
                // Apply sign
                if ("-".equals(sign)) {
                    result = -result;
                }
                
                // Apply coefficient if present
                if (coefficient != null && !coefficient.isEmpty()) {
                    result *= Double.parseDouble(coefficient);
                }
                
                // Apply numerator (this is the number in parentheses)
                if (numerator != null && !numerator.isEmpty()) {
                    result *= Double.parseDouble(numerator);
                }
                
                // Apply denominator
                if (denominator != null && !denominator.isEmpty()) {
                    double denom = Double.parseDouble(denominator);
                    if (denom == 0) {
                        throw new IllegalArgumentException("Division by zero in expression: " + expr);
                    }
                    result /= denom;
                }
                
                return result;
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid π expression: " + expr);
            }
        }
        
        // Try parsing standard π expressions
        Matcher piMatcher = PI_EXPRESSION.matcher(expr);
        if (piMatcher.matches()) {
            try {
                String sign = piMatcher.group(1);
                String coefficient = piMatcher.group(2);
                String operation = piMatcher.group(3);
                String operand = piMatcher.group(4);
                
                double result = 3.14159265;
                
                // Apply sign
                if ("-".equals(sign)) {
                    result = -result;
                }
                
                // Apply coefficient if present (number before pi)
                if (coefficient != null && !coefficient.isEmpty()) {
                    result *= Double.parseDouble(coefficient);
                }
                
                // Handle operations after pi
                if (operation != null && operand != null) {
                    double num = Double.parseDouble(operand);
                    if (operation.equals("*")) {
                        result *= num;  
                    } else if (operation.equals("/")) {
                        if (num == 0) {
                            throw new IllegalArgumentException("Division by zero in expression: " + expr);
                        }
                        result /= num;
                    }
                }
                
                return result;
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid π expression: " + expr);
            }
        }
        
        // Try parsing pi*number/number expressions like pi*2/3
        Matcher piMultiplyFractionMatcher = PI_MULTIPLY_FRACTION.matcher(expr);
        if (piMultiplyFractionMatcher.matches()) {
            try {
                String sign = piMultiplyFractionMatcher.group(1);
                String coefficient = piMultiplyFractionMatcher.group(2);
                String numerator = piMultiplyFractionMatcher.group(3);
                String denominator = piMultiplyFractionMatcher.group(4);

                double result = 3.14159265;

                // Apply sign
                if ("-".equals(sign)) {
                    result = -result;
                }

                // Apply coefficient if present
                if (coefficient != null && !coefficient.isEmpty()) {
                    result *= Double.parseDouble(coefficient);
                }

                // Apply numerator (multiply by this number)
                if (numerator != null && !numerator.isEmpty()) {
                    result *= Double.parseDouble(numerator);
                }

                // Apply denominator (divide by this number)
                if (denominator != null && !denominator.isEmpty()) {
                    double denom = Double.parseDouble(denominator);
                    if (denom == 0) {
                        throw new IllegalArgumentException("Division by zero in expression: " + expr);
                    }
                    result /= denom;
                }

                return result;
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid π expression: " + expr);
            }
        }

        throw new IllegalArgumentException("Unsupported angle expression: " + expr);
    }
    
    /**
     * Check if an expression contains π
     */
    public static boolean containsPi(String expression) {
        return expression != null && expression.toLowerCase().contains("pi");
    }
    
    /**
     * Validate that an angle expression can be parsed
     */
    public static boolean isValidAngleExpression(String expression) {
        try {
            parseAngle(expression);
            return true;
        } catch (IllegalArgumentException e) {
            return false;
        }
    }
    
    /**
     * Format an angle value for display
     */
    public static String formatAngle(double angleRadians) {
        // Check if it's a simple multiple of π
        double piMultiple = angleRadians / 3.14159265;
        
        if (Math.abs(piMultiple - Math.round(piMultiple)) < 1e-10) {
            int multiple = (int) Math.round(piMultiple);
            if (multiple == 0) return "0";
            if (multiple == 1) return "π";
            if (multiple == -1) return "-π";
            return multiple + "π";
        }
        
        // Check if it's a simple fraction of π
        for (int denom = 2; denom <= 12; denom++) {
            double numerator = angleRadians * denom / 3.14159265;
            if (Math.abs(numerator - Math.round(numerator)) < 1e-10) {
                int num = (int) Math.round(numerator);
                if (num == 0) return "0";
                if (num == 1) return "π/" + denom;
                if (num == -1) return "-π/" + denom;
                return num + "π/" + denom;
            }
        }
        
        // Fall back to decimal representation
        return String.format("%.6f", angleRadians);
    }
}
