package CLIQ.CLI;

import Engine.*;
import java.util.*;
import java.util.regex.*;

/**
 * Advanced Expression Evaluator for CLIQ Multi-Pass Compiler
 * 
 * This class handles complex expression evaluation including:
 * - Range expressions: range(n), range(start, end), range(start, end, step)
 * - Array indexing: array[index], array[end], array[-1], array[end-1]
 * - Arithmetic operations: +, -, *, /, %, ^ (power)
 * - Nested expressions: range(x+1), array[range(3)-1]
 * - Mathematical functions: pi, sin(), cos(), sqrt(), etc.
 * - Variable substitution with dependency resolution
 */
public class AdvancedExpressionEvaluator {
    
    // ==================== EVALUATION CONTEXT ====================
    
    public static class EvaluationContext {
        private final Map<String, Object> variables;
        private final Map<String, Integer> arraySizes;
        private final Map<String, List<String>> arrayValues;
        private final boolean strictMode;
        
        public EvaluationContext(boolean strictMode) {
            this.variables = new HashMap<>();
            this.arraySizes = new HashMap<>();
            this.arrayValues = new HashMap<>();
            this.strictMode = strictMode;
        }
        
        public void setVariable(String name, Object value) {
            variables.put(name, value);
        }
        
        public Object getVariable(String name) {
            return variables.get(name);
        }
        
        public void setArraySize(String name, int size) {
            arraySizes.put(name, size);
        }
        
        public int getArraySize(String name) {
            return arraySizes.getOrDefault(name, -1);
        }
        
        public void setArrayValues(String name, List<String> values) {
            arrayValues.put(name, new ArrayList<>(values));
            arraySizes.put(name, values.size());
        }
        
        public List<String> getArrayValues(String name) {
            return arrayValues.getOrDefault(name, new ArrayList<>());
        }
        
        public boolean hasVariable(String name) {
            return variables.containsKey(name);
        }
        
        public boolean hasArray(String name) {
            return arrayValues.containsKey(name);
        }
    }
    
    // ==================== EXPRESSION TOKENIZER ====================
    
    public static class ExpressionTokenizer {
        public static class Token {
            public enum Type {
                NUMBER, IDENTIFIER, OPERATOR, LPAREN, RPAREN, 
                LBRACKET, RBRACKET, COMMA, COLON, FUNCTION, EOF
            }
            
            public final Type type;
            public final String value;
            public final int position;
            
            public Token(Type type, String value, int position) {
                this.type = type;
                this.value = value;
                this.position = position;
            }
            
            @Override
            public String toString() {
                return String.format("Token(%s, '%s', %d)", type, value, position);
            }
        }
        
        private final String expression;
        private int position = 0;
        
        public ExpressionTokenizer(String expression) {
            this.expression = expression.trim();
        }
        
        public List<Token> tokenize() {
            List<Token> tokens = new ArrayList<>();
            
            while (position < expression.length()) {
                char current = expression.charAt(position);
                
                if (Character.isWhitespace(current)) {
                    position++;
                    continue;
                }
                
                if (Character.isDigit(current) || current == '.') {
                    tokens.add(readNumber());
                } else if (Character.isLetter(current) || current == '_') {
                    tokens.add(readIdentifier());
                } else if (isOperator(current)) {
                    tokens.add(readOperator());
                } else if (current == '(') {
                    tokens.add(new Token(Token.Type.LPAREN, "(", position++));
                } else if (current == ')') {
                    tokens.add(new Token(Token.Type.RPAREN, ")", position++));
                } else if (current == '[') {
                    tokens.add(new Token(Token.Type.LBRACKET, "[", position++));
                } else if (current == ']') {
                    tokens.add(new Token(Token.Type.RBRACKET, "]", position++));
                } else if (current == ',') {
                    tokens.add(new Token(Token.Type.COMMA, ",", position++));
                } else if (current == ':') {
                    tokens.add(new Token(Token.Type.COLON, ":", position++));
                } else {
                    throw new RuntimeException("Unexpected character: " + current + " at position " + position);
                }
            }
            
            tokens.add(new Token(Token.Type.EOF, "", position));
            return tokens;
        }
        
        private Token readNumber() {
            StringBuilder sb = new StringBuilder();
            int start = position;
            
            while (position < expression.length() && 
                   (Character.isDigit(expression.charAt(position)) || expression.charAt(position) == '.')) {
                sb.append(expression.charAt(position++));
            }
            
            return new Token(Token.Type.NUMBER, sb.toString(), start);
        }
        
        private Token readIdentifier() {
            StringBuilder sb = new StringBuilder();
            int start = position;
            
            while (position < expression.length() && 
                   (Character.isLetterOrDigit(expression.charAt(position)) || expression.charAt(position) == '_')) {
                sb.append(expression.charAt(position++));
            }
            
            String value = sb.toString();
            Token.Type type = isFunction(value) ? Token.Type.FUNCTION : Token.Type.IDENTIFIER;
            return new Token(type, value, start);
        }
        
        private Token readOperator() {
            char current = expression.charAt(position);
            char next = position + 1 < expression.length() ? expression.charAt(position + 1) : '\0';
            
            // Check for two-character operators
            if ((current == '=' && next == '=') ||
                (current == '!' && next == '=') ||
                (current == '<' && next == '=') ||
                (current == '>' && next == '=') ||
                (current == '&' && next == '&') ||
                (current == '|' && next == '|')) {
                String op = expression.substring(position, position + 2);
                position += 2;
                return new Token(Token.Type.OPERATOR, op, position - 2);
            }
            
            // Single character operator
            position++;
            return new Token(Token.Type.OPERATOR, String.valueOf(current), position - 1);
        }
        
        private boolean isOperator(char c) {
            return "+-*/%=<>!&|^".indexOf(c) >= 0;
        }
        
        private boolean isFunction(String identifier) {
            return "range sin cos tan sqrt abs log exp floor ceil round pi".contains(identifier);
        }
    }
    
    // ==================== EXPRESSION PARSER ====================
    
    public static class ExpressionParser {
        private final List<ExpressionTokenizer.Token> tokens;
        private int current = 0;
        private final EvaluationContext context;
        
        public ExpressionParser(List<ExpressionTokenizer.Token> tokens, EvaluationContext context) {
            this.tokens = tokens;
            this.context = context;
        }
        
        public Object parse() {
            return parseExpression();
        }
        
        private Object parseExpression() {
            return parseLogicalOr();
        }
        
        private Object parseLogicalOr() {
            Object left = parseLogicalAnd();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "||")) {
                Object right = parseLogicalAnd();
                left = evaluateLogicalOperation(left, right, "||");
            }
            
            return left;
        }
        
        private Object parseLogicalAnd() {
            Object left = parseEquality();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "&&")) {
                Object right = parseEquality();
                left = evaluateLogicalOperation(left, right, "&&");
            }
            
            return left;
        }
        
        private Object parseEquality() {
            Object left = parseComparison();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "==", "!=")) {
                String operator = previous().value;
                Object right = parseComparison();
                left = evaluateComparison(left, right, operator);
            }
            
            return left;
        }
        
        private Object parseComparison() {
            Object left = parseTerm();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "<", "<=", ">", ">=")) {
                String operator = previous().value;
                Object right = parseTerm();
                left = evaluateComparison(left, right, operator);
            }
            
            return left;
        }
        
        private Object parseTerm() {
            Object left = parseFactor();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "+", "-")) {
                String operator = previous().value;
                Object right = parseFactor();
                left = evaluateArithmetic(left, right, operator);
            }
            
            return left;
        }
        
        private Object parseFactor() {
            Object left = parsePower();
            
            while (match(ExpressionTokenizer.Token.Type.OPERATOR, "*", "/", "%")) {
                String operator = previous().value;
                Object right = parsePower();
                left = evaluateArithmetic(left, right, operator);
            }
            
            return left;
        }
        
        private Object parsePower() {
            Object left = parseUnary();
            
            if (match(ExpressionTokenizer.Token.Type.OPERATOR, "^")) {
                Object right = parseUnary();
                left = evaluateArithmetic(left, right, "^");
            }
            
            return left;
        }
        
        private Object parseUnary() {
            if (match(ExpressionTokenizer.Token.Type.OPERATOR, "-", "!")) {
                String operator = previous().value;
                Object right = parseUnary();
                return evaluateUnary(right, operator);
            }
            
            return parsePrimary();
        }
        
        private Object parsePrimary() {
            if (match(ExpressionTokenizer.Token.Type.NUMBER)) {
                return parseNumber(previous().value);
            }
            
            if (match(ExpressionTokenizer.Token.Type.IDENTIFIER)) {
                return parseIdentifier(previous().value);
            }
            
            if (match(ExpressionTokenizer.Token.Type.FUNCTION)) {
                return parseFunction(previous().value);
            }
            
            if (match(ExpressionTokenizer.Token.Type.LPAREN)) {
                Object expr = parseExpression();
                consume(ExpressionTokenizer.Token.Type.RPAREN, "Expect ')' after expression.");
                return expr;
            }
            
            if (match(ExpressionTokenizer.Token.Type.LBRACKET)) {
                return parseArrayAccess();
            }
            
            throw new RuntimeException("Unexpected token: " + peek());
        }
        
        private Object parseNumber(String value) {
            try {
                if (value.contains(".")) {
                    return Double.parseDouble(value);
                } else {
                    return Integer.parseInt(value);
                }
            } catch (NumberFormatException e) {
                throw new RuntimeException("Invalid number: " + value);
            }
        }
        
        private Object parseIdentifier(String name) {
            if (context.hasVariable(name)) {
                return context.getVariable(name);
            }
            
            if (name.equals("end")) {
                return "end"; // Special keyword for array indexing
            }
            
            if (name.equals("pi")) {
                return Math.PI;
            }
            
            // Return as string if not found
            return name;
        }
        
        private Object parseFunction(String functionName) {
            consume(ExpressionTokenizer.Token.Type.LPAREN, "Expect '(' after function name.");
            
            List<Object> arguments = new ArrayList<>();
            if (!check(ExpressionTokenizer.Token.Type.RPAREN)) {
                do {
                    arguments.add(parseExpression());
                } while (match(ExpressionTokenizer.Token.Type.COMMA));
            }
            
            consume(ExpressionTokenizer.Token.Type.RPAREN, "Expect ')' after arguments.");
            
            return evaluateFunction(functionName, arguments);
        }
        
        private Object parseArrayAccess() {
            Object arrayExpr = parseExpression();
            consume(ExpressionTokenizer.Token.Type.RBRACKET, "Expect ']' after array index.");
            
            if (arrayExpr instanceof String) {
                String arrayName = (String) arrayExpr;
                if (context.hasArray(arrayName)) {
                    // This is an array access like array[index]
                    // The actual index resolution happens in a separate pass
                    return new ArrayAccess(arrayName, null);
                }
            }
            
            return arrayExpr;
        }
        
        private Object evaluateFunction(String functionName, List<Object> arguments) {
            switch (functionName.toLowerCase()) {
                case "range":
                    return evaluateRange(arguments);
                case "sin":
                    return Math.sin(toDouble(arguments.get(0)));
                case "cos":
                    return Math.cos(toDouble(arguments.get(0)));
                case "tan":
                    return Math.tan(toDouble(arguments.get(0)));
                case "sqrt":
                    return Math.sqrt(toDouble(arguments.get(0)));
                case "abs":
                    return Math.abs(toDouble(arguments.get(0)));
                case "log":
                    return Math.log(toDouble(arguments.get(0)));
                case "exp":
                    return Math.exp(toDouble(arguments.get(0)));
                case "floor":
                    return Math.floor(toDouble(arguments.get(0)));
                case "ceil":
                    return Math.ceil(toDouble(arguments.get(0)));
                case "round":
                    return Math.round(toDouble(arguments.get(0)));
                case "pi":
                    return Math.PI;
                default:
                    throw new RuntimeException("Unknown function: " + functionName);
            }
        }
        
        private Object evaluateRange(List<Object> arguments) {
            if (arguments.size() == 1) {
                int end = toInt(arguments.get(0));
                return new RangeExpression(0, end, 1);
            } else if (arguments.size() == 2) {
                int start = toInt(arguments.get(0));
                int end = toInt(arguments.get(1));
                return new RangeExpression(start, end, 1);
            } else if (arguments.size() == 3) {
                int start = toInt(arguments.get(0));
                int end = toInt(arguments.get(1));
                int step = toInt(arguments.get(2));
                return new RangeExpression(start, end, step);
            } else {
                throw new RuntimeException("range() expects 1, 2, or 3 arguments");
            }
        }
        
        private Object evaluateArithmetic(Object left, Object right, String operator) {
            double leftVal = toDouble(left);
            double rightVal = toDouble(right);
            
            switch (operator) {
                case "+": return leftVal + rightVal;
                case "-": return leftVal - rightVal;
                case "*": return leftVal * rightVal;
                case "/": 
                    if (rightVal == 0) throw new RuntimeException("Division by zero");
                    return leftVal / rightVal;
                case "%": return leftVal % rightVal;
                case "^": return Math.pow(leftVal, rightVal);
                default: throw new RuntimeException("Unknown operator: " + operator);
            }
        }
        
        private Object evaluateComparison(Object left, Object right, String operator) {
            double leftVal = toDouble(left);
            double rightVal = toDouble(right);
            
            switch (operator) {
                case "==": return leftVal == rightVal;
                case "!=": return leftVal != rightVal;
                case "<": return leftVal < rightVal;
                case "<=": return leftVal <= rightVal;
                case ">": return leftVal > rightVal;
                case ">=": return leftVal >= rightVal;
                default: throw new RuntimeException("Unknown comparison operator: " + operator);
            }
        }
        
        private Object evaluateLogicalOperation(Object left, Object right, String operator) {
            boolean leftVal = toBoolean(left);
            boolean rightVal = toBoolean(right);
            
            switch (operator) {
                case "&&": return leftVal && rightVal;
                case "||": return leftVal || rightVal;
                default: throw new RuntimeException("Unknown logical operator: " + operator);
            }
        }
        
        private Object evaluateUnary(Object operand, String operator) {
            double value = toDouble(operand);
            
            switch (operator) {
                case "-": return -value;
                case "!": return !toBoolean(operand);
                default: throw new RuntimeException("Unknown unary operator: " + operator);
            }
        }
        
        private double toDouble(Object value) {
            if (value instanceof Number) {
                return ((Number) value).doubleValue();
            } else if (value instanceof String) {
                try {
                    return Double.parseDouble((String) value);
                } catch (NumberFormatException e) {
                    throw new RuntimeException("Cannot convert '" + value + "' to number");
                }
            } else if (value instanceof Boolean) {
                return ((Boolean) value) ? 1.0 : 0.0;
            } else {
                throw new RuntimeException("Cannot convert " + value.getClass() + " to number");
            }
        }
        
        private int toInt(Object value) {
            return (int) toDouble(value);
        }
        
        private boolean toBoolean(Object value) {
            if (value instanceof Boolean) {
                return (Boolean) value;
            } else if (value instanceof Number) {
                return ((Number) value).doubleValue() != 0;
            } else if (value instanceof String) {
                return !((String) value).isEmpty();
            } else {
                return value != null;
            }
        }
        
        private boolean match(ExpressionTokenizer.Token.Type type, String... values) {
            for (String value : values) {
                if (check(type, value)) {
                    advance();
                    return true;
                }
            }
            return false;
        }
        
        private boolean check(ExpressionTokenizer.Token.Type type) {
            return !isAtEnd() && peek().type == type;
        }
        
        private boolean check(ExpressionTokenizer.Token.Type type, String value) {
            return !isAtEnd() && peek().type == type && peek().value.equals(value);
        }
        
        private ExpressionTokenizer.Token advance() {
            if (!isAtEnd()) current++;
            return previous();
        }
        
        private boolean isAtEnd() {
            return peek().type == ExpressionTokenizer.Token.Type.EOF;
        }
        
        private ExpressionTokenizer.Token peek() {
            return tokens.get(current);
        }
        
        private ExpressionTokenizer.Token previous() {
            return tokens.get(current - 1);
        }
        
        private ExpressionTokenizer.Token consume(ExpressionTokenizer.Token.Type type, String message) {
            if (check(type)) return advance();
            throw new RuntimeException(message + " Got: " + peek());
        }
    }
    
    // ==================== SPECIAL EXPRESSION TYPES ====================
    
    public static class RangeExpression {
        public final int start;
        public final int end;
        public final int step;
        
        public RangeExpression(int start, int end, int step) {
            this.start = start;
            this.end = end;
            this.step = step;
        }
        
        public List<Integer> evaluate() {
            List<Integer> result = new ArrayList<>();
            for (int i = start; i < end; i += step) {
                result.add(i);
            }
            return result;
        }
        
        public int size() {
            return (end - start + step - 1) / step;
        }
        
        @Override
        public String toString() {
            if (step == 1) {
                return String.format("range(%d,%d)", start, end);
            } else {
                return String.format("range(%d,%d,%d)", start, end, step);
            }
        }
    }
    
    public static class ArrayAccess {
        public final String arrayName;
        public final Object index;
        
        public ArrayAccess(String arrayName, Object index) {
            this.arrayName = arrayName;
            this.index = index;
        }
        
        @Override
        public String toString() {
            return arrayName + "[" + index + "]";
        }
    }
    
    // ==================== MAIN EVALUATION METHODS ====================
    
    private final EvaluationContext context;
    
    public AdvancedExpressionEvaluator(EvaluationContext context) {
        this.context = context;
    }
    
    public Object evaluate(String expression) {
        try {
            ExpressionTokenizer tokenizer = new ExpressionTokenizer(expression);
            List<ExpressionTokenizer.Token> tokens = tokenizer.tokenize();
            
            ExpressionParser parser = new ExpressionParser(tokens, context);
            Object result = parser.parse();
            
            // Post-process special types
            if (result instanceof RangeExpression) {
                RangeExpression range = (RangeExpression) result;
                List<Integer> values = range.evaluate();
                List<String> stringValues = new ArrayList<>();
                for (Integer val : values) {
                    stringValues.add(val.toString());
                }
                return String.join(",", stringValues);
            }
            
            return result;
            
        } catch (Exception e) {
            if (context.strictMode) {
                throw new RuntimeException("Failed to evaluate expression: " + expression + " - " + e.getMessage(), e);
            } else {
                System.err.println("Warning: Failed to evaluate expression: " + expression + " - " + e.getMessage());
                return expression; // Return original expression as fallback
            }
        }
    }
    
    public String evaluateToString(String expression) {
        Object result = evaluate(expression);
        if (result != null) {
            return result.toString();
        }
        return expression;
    }
    
    public int evaluateToInt(String expression) {
        Object result = evaluate(expression);
        if (result instanceof Number) {
            return ((Number) result).intValue();
        } else if (result instanceof String) {
            try {
                return Integer.parseInt((String) result);
            } catch (NumberFormatException e) {
                throw new RuntimeException("Cannot convert '" + result + "' to integer");
            }
        } else {
            throw new RuntimeException("Cannot convert " + result + " to integer");
        }
    }
    
    public double evaluateToDouble(String expression) {
        Object result = evaluate(expression);
        if (result instanceof Number) {
            return ((Number) result).doubleValue();
        } else if (result instanceof String) {
            try {
                return Double.parseDouble((String) result);
            } catch (NumberFormatException e) {
                throw new RuntimeException("Cannot convert '" + result + "' to double");
            }
        } else {
            throw new RuntimeException("Cannot convert " + result + " to double");
        }
    }
    
    // ==================== UTILITY METHODS ====================
    
    public static EvaluationContext createContext() {
        return new EvaluationContext(false);
    }
    
    public static EvaluationContext createStrictContext() {
        return new EvaluationContext(true);
    }
    
    public static boolean isRangeExpression(String expression) {
        return expression.trim().startsWith("range(") && expression.endsWith(")");
    }
    
    public static boolean isArrayAccess(String expression) {
        return expression.contains("[") && expression.endsWith("]");
    }
    
    public static String extractArrayName(String arrayAccess) {
        int bracketIndex = arrayAccess.indexOf('[');
        if (bracketIndex > 0) {
            return arrayAccess.substring(0, bracketIndex);
        }
        return arrayAccess;
    }
    
    public static String extractIndexExpression(String arrayAccess) {
        int start = arrayAccess.indexOf('[');
        int end = arrayAccess.lastIndexOf(']');
        if (start >= 0 && end > start) {
            return arrayAccess.substring(start + 1, end);
        }
        return "";
    }
}