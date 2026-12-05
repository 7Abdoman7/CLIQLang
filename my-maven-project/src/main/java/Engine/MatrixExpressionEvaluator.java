package Engine;

import java.util.Stack;
import java.util.regex.Pattern;
import java.util.regex.Matcher;

/**
 * A mathematical expression evaluator for matrix elements.
 * Handles expressions like e^(pi/4), sin(pi/2), cos(0), sqrt(2), etc.
 */
public class MatrixExpressionEvaluator {
    
    private static final float PI = 3.14159265f;
    private static final float E = 2.71828183f;
    
    /**
     * Evaluates a mathematical expression and returns a Complex number
     * @param expression The expression to evaluate
     * @return Complex result of the evaluation
     */
    public static Complex evaluateExpression(String expression) {
        try {
            expression = expression.trim();
            
            // Handle special constants
            expression = expression.replace("pi", String.valueOf(PI));
            expression = expression.replace("e", String.valueOf(E));
            
            // Handle basic operations
            double result = evaluateBasicExpression(expression);
            return new Complex((float)result);
        } catch (Exception e) {
            // If evaluation fails, try to parse as a complex number directly
            try {
                return Complex.parseComplex(expression);
            } catch (Exception ex) {
                System.err.println("Failed to evaluate expression: " + expression + " - " + ex.getMessage());
                return new Complex(0); // Default to 0
            }
        }
    }
    
    /**
     * Evaluates basic mathematical expressions
     */
    private static double evaluateBasicExpression(String expr) {
        expr = expr.replace(" ", "");
        
        // Handle exponential notation like E^x or e^x
        Pattern expPattern = Pattern.compile("(\\d*\\.?\\d*[eE]?)\\^\\(([^)]+)\\)");
        Matcher expMatcher = expPattern.matcher(expr);
        while (expMatcher.find()) {
            double base = parseBase(expMatcher.group(1));
            double exponent = evaluateBasicExpression(expMatcher.group(2));
            double result = Math.pow(base, exponent);
            expr = expr.replace(expMatcher.group(0), String.valueOf(result));
            expMatcher = expPattern.matcher(expr);
        }
        
        // Handle simple exponential like 2^3
        Pattern simpleExpPattern = Pattern.compile("(\\d+(?:\\.\\d+)?)\\^(\\d+(?:\\.\\d+)?)");
        Matcher simpleExpMatcher = simpleExpPattern.matcher(expr);
        while (simpleExpMatcher.find()) {
            double base = Double.parseDouble(simpleExpMatcher.group(1));
            double exponent = Double.parseDouble(simpleExpMatcher.group(2));
            double result = Math.pow(base, exponent);
            expr = expr.replace(simpleExpMatcher.group(0), String.valueOf(result));
            simpleExpMatcher = simpleExpPattern.matcher(expr);
        }
        
        // Handle functions like sin(), cos(), sqrt(), etc.
        expr = handleMathFunctions(expr);
        
        // Handle basic arithmetic
        return evaluateArithmetic(expr);
    }
    
    private static double parseBase(String baseStr) {
        if (baseStr.isEmpty() || baseStr.equals("e") || baseStr.equals("E")) {
            return E;
        }
        try {
            return Double.parseDouble(baseStr);
        } catch (NumberFormatException e) {
            return E; // Default to e for exponential
        }
    }
    
    /**
     * Handles mathematical functions like sin, cos, sqrt, etc.
     */
    private static String handleMathFunctions(String expr) {
        // Handle sin function
        Pattern sinPattern = Pattern.compile("sin\\(([^)]+)\\)");
        Matcher sinMatcher = sinPattern.matcher(expr);
        while (sinMatcher.find()) {
            double arg = evaluateBasicExpression(sinMatcher.group(1));
            double result = Math.sin(arg);
            expr = expr.replace(sinMatcher.group(0), String.valueOf(result));
            sinMatcher = sinPattern.matcher(expr);
        }
        
        // Handle cos function
        Pattern cosPattern = Pattern.compile("cos\\(([^)]+)\\)");
        Matcher cosMatcher = cosPattern.matcher(expr);
        while (cosMatcher.find()) {
            double arg = evaluateBasicExpression(cosMatcher.group(1));
            double result = Math.cos(arg);
            expr = expr.replace(cosMatcher.group(0), String.valueOf(result));
            cosMatcher = cosPattern.matcher(expr);
        }
        
        // Handle sqrt function
        Pattern sqrtPattern = Pattern.compile("sqrt\\(([^)]+)\\)");
        Matcher sqrtMatcher = sqrtPattern.matcher(expr);
        while (sqrtMatcher.find()) {
            double arg = evaluateBasicExpression(sqrtMatcher.group(1));
            double result = Math.sqrt(arg);
            expr = expr.replace(sqrtMatcher.group(0), String.valueOf(result));
            sqrtMatcher = sqrtPattern.matcher(expr);
        }
        
        return expr;
    }
    
    /**
     * Evaluates basic arithmetic expressions using a simple evaluator
     */
    private static double evaluateArithmetic(String expr) {
        try {
            // Simple cases first
            if (expr.matches("\\d+(\\.\\d+)?")) {
                return Double.parseDouble(expr);
            }
            
            // Handle division
            if (expr.contains("/")) {
                String[] parts = expr.split("/", 2);
                if (parts.length == 2) {
                    double numerator = evaluateArithmetic(parts[0]);
                    double denominator = evaluateArithmetic(parts[1]);
                    return numerator / denominator;
                }
            }
            
            // Handle multiplication
            if (expr.contains("*")) {
                String[] parts = expr.split("\\*", 2);
                if (parts.length == 2) {
                    double left = evaluateArithmetic(parts[0]);
                    double right = evaluateArithmetic(parts[1]);
                    return left * right;
                }
            }
            
            // Handle addition
            if (expr.contains("+") && !expr.startsWith("+")) {
                String[] parts = expr.split("\\+", 2);
                if (parts.length == 2) {
                    double left = evaluateArithmetic(parts[0]);
                    double right = evaluateArithmetic(parts[1]);
                    return left + right;
                }
            }
            
            // Handle subtraction
            if (expr.contains("-") && !expr.startsWith("-")) {
                int lastMinus = expr.lastIndexOf("-");
                if (lastMinus > 0) {
                    String left = expr.substring(0, lastMinus);
                    String right = expr.substring(lastMinus + 1);
                    return evaluateArithmetic(left) - evaluateArithmetic(right);
                }
            }
            
            return Double.parseDouble(expr);
        } catch (Exception e) {
            throw new RuntimeException("Cannot evaluate arithmetic expression: " + expr, e);
        }
    }
}
