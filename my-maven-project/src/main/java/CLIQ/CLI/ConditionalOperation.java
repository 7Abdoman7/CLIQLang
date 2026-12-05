package CLIQ.CLI;

import Engine.*;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Represents a conditional operation that executes gates based on measurement results
 */
public class ConditionalOperation extends GateOperation {
    private final String condition;
    private final List<String> conditionalBody;
    private final List<ConditionTerm> parsedConditions;
    // New: AST root for full boolean expression with parentheses and precedence
    private final BoolNode conditionAst;
    
    public ConditionalOperation(String condition, List<String> conditionalBody, int lineNumber) {
        super("CONDITIONAL", "[]", "[]", lineNumber);
        this.condition = condition;
        this.conditionalBody = new ArrayList<>(conditionalBody);
        this.parsedConditions = parseCondition(condition);
        this.conditionAst = parseConditionAst(condition);
    }
    
    /**
     * Parse condition string into individual condition terms
     */
    private List<ConditionTerm> parseCondition(String condition) {
        List<ConditionTerm> terms = new ArrayList<>();
        
        try {
            // Pattern to match conditions like [0] == 1, [1] == 0, etc.
            Pattern conditionPattern = Pattern.compile("\\[([0-9]+)\\]\\s*(==|!=)\\s*([0-9]+)");
            
            // Split by && and || operators
            String[] parts = condition.split("\\s+(&&|and|\\|\\||or)\\s+");
            String[] operators = extractOperators(condition);
            
            for (int i = 0; i < parts.length; i++) {
                String part = parts[i].trim();
                Matcher matcher = conditionPattern.matcher(part);
                
                if (matcher.matches()) {
                    int qubitIndex = Integer.parseInt(matcher.group(1));
                    String operator = matcher.group(2);
                    int expectedValue = Integer.parseInt(matcher.group(3));
                    
                    String logicalOp = (i > 0) ? operators[i-1] : null;
                    terms.add(new ConditionTerm(qubitIndex, operator, expectedValue, logicalOp));
                } else {
                    // For simple conditions like "condition1", create a dummy term
                    String logicalOp = (i > 0) ? operators[i-1] : null;
                    terms.add(new ConditionTerm(-1, "==", 1, logicalOp));
                }
            }
        } catch (Exception e) {
            // If parsing fails, create a simple dummy condition
            terms.add(new ConditionTerm(-1, "==", 1, null));
        }
        
        return terms;
    }
    
    // New: Full expression parser with precedence and parentheses
    private BoolNode parseConditionAst(String text) {
        try {
            return new ConditionParser(text).parse();
        } catch (Exception e) {
            return null; // Fallback to legacy list-based evaluation
        }
    }
    
    /**
     * Extract logical operators (&&, ||) from condition string
     */
    private String[] extractOperators(String condition) {
        Pattern opPattern = Pattern.compile("\\s+(&&|and|\\|\\||or)\\s+");
        Matcher matcher = opPattern.matcher(condition);
        
        List<String> operators = new ArrayList<>();
        while (matcher.find()) {
            String op = matcher.group(1);
            // Normalize operators
            if ("and".equals(op)) op = "&&";
            if ("or".equals(op)) op = "||";
            operators.add(op);
        }
        
        return operators.toArray(new String[0]);
    }
    
    /**
     * Evaluate the condition based on current measurement results
     */
    public boolean evaluateCondition(Map<Integer, Integer> measurementResults) {
        // Prefer the new AST-based evaluator when available
        if (conditionAst != null) {
            return conditionAst.evaluate(measurementResults);
        }
        
        if (parsedConditions.isEmpty()) {
            return false;
        }
        
        boolean result = evaluateTerm(parsedConditions.get(0), measurementResults);
        
        for (int i = 1; i < parsedConditions.size(); i++) {
            ConditionTerm term = parsedConditions.get(i);
            boolean termResult = evaluateTerm(term, measurementResults);
            
            if ("&&".equals(term.getLogicalOperator())) {
                result = result && termResult;
            } else if ("||".equals(term.getLogicalOperator())) {
                result = result || termResult;
            }
        }
        
        return result;
    }
    
    /**
     * Evaluate a single condition term
     */
    private boolean evaluateTerm(ConditionTerm term, Map<Integer, Integer> measurementResults) {
        Integer actualValue = measurementResults.get(term.getQubitIndex());
        
        // If no measurement result available, assume 0
        if (actualValue == null) {
            actualValue = 0;
        }
        
        if ("==".equals(term.getOperator())) {
            return actualValue.equals(term.getExpectedValue());
        } else if ("!=".equals(term.getOperator())) {
            return !actualValue.equals(term.getExpectedValue());
        }
        
        return false;
    }
    
    /**
     * Get the operations to execute if condition is met
     */
    public List<GateOperation> getConditionalOperations(Map<String, Matrix> customMatrices) throws Exception {
        List<GateOperation> operations = new ArrayList<>();
        
        // Parse each line in the conditional body, handling nested structures
        int i = 0;
        while (i < conditionalBody.size()) {
            String line = conditionalBody.get(i);
            int lineNumber = getLineNumber() + i + 1;
            
            // Check for for loop expansion
            Pattern forLoopStartPattern = Pattern.compile("^for\\s*\\[\\s*(\\d+)\\s*\\]\\s*:\\s*$");
            Matcher forLoopStartMatcher = forLoopStartPattern.matcher(line.trim());
            if (forLoopStartMatcher.matches()) {
                int iterations = Integer.parseInt(forLoopStartMatcher.group(1));
                
                // Find the loop body within the conditional body
                List<String> loopBody = extractNestedBlock(conditionalBody, line);
                
                // Expand the loop by adding each iteration's operations
                for (int iter = 0; iter < iterations; iter++) {
                    operations.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, lineNumber + iter));
                    List<GateOperation> loopOps = expandLoopBody(loopBody, lineNumber + iter, customMatrices);
                    operations.addAll(loopOps);
                }
                
                // Skip past the loop body and end statement
                i += loopBody.size() + 2; // +1 for loop start, +1 for end
                continue;
            }
            
            GateOperation op = parseConditionalLine(line, lineNumber, customMatrices);
            if (op != null) {
                operations.add(op);
            }
            i++;
        }
        
        return operations;
    }
    
    /**
     * Parse a single line from the conditional body
     */
    private GateOperation parseConditionalLine(String line, int lineNumber, Map<String, Matrix> customMatrices) throws Exception {
        line = line.trim();
        
        // Check for nested conditional statements
        Pattern conditionalStartPattern = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$");
        Matcher conditionalStartMatcher = conditionalStartPattern.matcher(line);
        if (conditionalStartMatcher.matches()) {
            // This is a nested conditional - we need to parse the nested block
            String nestedCondition = conditionalStartMatcher.group(1).trim();
            
            // Find the nested conditional body by looking ahead in the conditionalBody list
            List<String> nestedBody = extractNestedBlock(conditionalBody, line);
            
            // Create a new conditional operation for the nested condition
            return new ConditionalOperation(nestedCondition, nestedBody, lineNumber);
        }
        
        // Check for end statements (should be handled by the nested block extraction)
        if (line.matches("^end\\s*$")) {
            return null; // Skip end statements
        }
        
        // For loop statements are now handled in getConditionalOperations method
        // Skip individual for loop lines here since they're processed at a higher level
        if (line.matches("^for\\s*\\[\\s*(\\d+)\\s*\\]\\s*:\\s*$")) {
            return null; // Skip - handled by getConditionalOperations
        }
        
        // Pattern for measurement operation using MEASURE keyword
        Pattern measureKeywordPattern = Pattern.compile("^MEASURE\\s+(\\[.*?\\])\\s*$", Pattern.CASE_INSENSITIVE);
        Matcher measureKeywordMatcher = measureKeywordPattern.matcher(line);
        if (measureKeywordMatcher.matches()) {
            String targets = measureKeywordMatcher.group(1).trim();
            return new GateOperation("MEASUREMENT", "[]", targets, lineNumber);
        }
        
        // Pattern for parametric gates
        Pattern parametricGatePattern = Pattern.compile("^([A-Za-z]+)\\(([^)]+)\\)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
        Matcher parametricMatcher = parametricGatePattern.matcher(line);
        if (parametricMatcher.matches()) {
            String gateName = parametricMatcher.group(1).trim();
            String angleExpr = parametricMatcher.group(2).trim();
            String controls = parametricMatcher.group(3).trim();
            String targets = parametricMatcher.group(4).trim();
            
            try {
                double angleRadians = AngleParser.parseAngle(angleExpr);
                Matrix gateMatrix = createParametricGateMatrix(gateName, angleRadians);
                String uniqueGateName = gateName + "_conditional_" + lineNumber + "_" + 
                    AngleParser.formatAngle(angleRadians).replace("/", "div").replace("*", "mul").replace("-", "neg");
                
                customMatrices.put(uniqueGateName, gateMatrix);
                ExpressionParser.fireMathlibEvent(uniqueGateName, null, "current circuit", gateMatrix, MathlibEvent.ADD);
                
                return new GateOperation(uniqueGateName, controls, targets, lineNumber);
            } catch (IllegalArgumentException e) {
                throw new Exception("Invalid angle expression in conditional " + gateName + " on line " + lineNumber + ": " + e.getMessage());
            }
        }
        
        // Pattern for regular operations
        Pattern operationPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
        Matcher operationMatcher = operationPattern.matcher(line);
        if (operationMatcher.matches()) {
            String gateName = operationMatcher.group(1).trim();
            String controls = operationMatcher.group(2).trim();
            String targets = operationMatcher.group(3).trim();
            return new GateOperation(gateName, controls, targets, lineNumber);
        }
        
        // Check for operation pattern with only one bracket (treat as targets with empty controls)
        Pattern singleBracketPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*$");
        Matcher singleBracketMatcher = singleBracketPattern.matcher(line);
        if (singleBracketMatcher.matches()) {
            String gateName = singleBracketMatcher.group(1).trim();
            String targets = singleBracketMatcher.group(2).trim();
            return new GateOperation(gateName, "[]", targets, lineNumber);
        }
        
        return null;
    }
    
    /**
     * Extract a nested block (conditional or loop) from the conditional body
     */
    private List<String> extractNestedBlock(List<String> body, String startLine) {
        List<String> nestedBlock = new ArrayList<>();
        int startIndex = body.indexOf(startLine);
        
        if (startIndex == -1) return nestedBlock;
        
        int nestedLevel = 0;
        for (int i = startIndex + 1; i < body.size(); i++) {
            String line = body.get(i).trim();
            
            if (line.matches("^if\\s+.*:\\s*$") || line.matches("^for\\s*\\[.*\\]\\s*:\\s*$")) {
                nestedLevel++;
            }
            
            if (line.matches("^end\\s*$")) {
                if (nestedLevel == 0) {
                    break; // Found the matching end
                } else {
                    nestedLevel--;
                }
            }
            
            nestedBlock.add(line);
        }
        
        return nestedBlock;
    }
    
    /**
     * Expand a loop body within a conditional block
     */
    private List<GateOperation> expandLoopBody(List<String> loopBody, int baseLineNumber, Map<String, Matrix> customMatrices) throws Exception {
        List<GateOperation> operations = new ArrayList<>();
        
        for (int i = 0; i < loopBody.size(); i++) {
            String line = loopBody.get(i).trim();
            int lineNumber = baseLineNumber + i;
            
            if (line.isEmpty() || line.startsWith("#") || line.matches("^end\\s*$")) {
                continue; // Skip empty lines, comments, and end statements
            }
            
            // Check for nested conditional statements within the loop
            Pattern conditionalStartPattern = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$");
            Matcher conditionalStartMatcher = conditionalStartPattern.matcher(line);
            if (conditionalStartMatcher.matches()) {
                String nestedCondition = conditionalStartMatcher.group(1).trim();
                
                // Find the nested conditional body within the loop body
                List<String> nestedBody = extractNestedBlockFromList(loopBody, i);
                
                // Create a new conditional operation for the nested condition
                operations.add(new ConditionalOperation(nestedCondition, nestedBody, lineNumber));
                
                // Skip past the nested block
                i += nestedBody.size() + 1; // +1 for the end statement
                continue;
            }
            
            // Check for nested for loops within the loop
            Pattern forLoopStartPattern = Pattern.compile("^for\\s*\\[\\s*(\\d+)\\s*\\]\\s*:\\s*$");
            Matcher forLoopStartMatcher = forLoopStartPattern.matcher(line);
            if (forLoopStartMatcher.matches()) {
                int iterations = Integer.parseInt(forLoopStartMatcher.group(1));
                
                // Find the nested loop body within the current loop body
                List<String> nestedLoopBody = extractNestedBlockFromList(loopBody, i);
                
                // Recursively expand the nested loop
                for (int iter = 0; iter < iterations; iter++) {
                    operations.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, lineNumber + iter));
                    List<GateOperation> nestedOps = expandLoopBody(nestedLoopBody, lineNumber + iter, customMatrices);
                    operations.addAll(nestedOps);
                }
                
                // Skip past the nested block
                i += nestedLoopBody.size() + 1; // +1 for the end statement
                continue;
            }
            
            // Parse regular operations within the loop
            GateOperation op = parseConditionalLine(line, lineNumber, customMatrices);
            if (op != null) {
                operations.add(op);
            }
        }
        
        return operations;
    }
    
    /**
     * Extract a nested block from a list starting at a specific index
     */
    private List<String> extractNestedBlockFromList(List<String> body, int startIndex) {
        List<String> nestedBlock = new ArrayList<>();
        
        int nestedLevel = 0;
        for (int i = startIndex + 1; i < body.size(); i++) {
            String line = body.get(i).trim();
            
            if (line.matches("^if\\s+.*:\\s*$") || line.matches("^for\\s*\\[.*\\]\\s*:\\s*$")) {
                nestedLevel++;
            }
            
            if (line.matches("^end\\s*$")) {
                if (nestedLevel == 0) {
                    break; // Found the matching end
                } else {
                    nestedLevel--;
                }
            }
            
            nestedBlock.add(line);
        }
        
        return nestedBlock;
    }
    
    /**
     * Create matrix for parametric gates within conditionals
     */
    private Matrix createParametricGateMatrix(String gateName, double angleRadians) throws Exception {
        switch (gateName.toUpperCase()) {
            case "PH":
                return createPhaseMatrix(angleRadians);
            case "RPH":
                return createRelativePhaseMatrix(angleRadians);
            case "RX":
                return createRxMatrix(angleRadians);
            case "RY":
                return createRyMatrix(angleRadians);
            case "RZ":
                return createRzMatrix(angleRadians);
            default:
                throw new Exception("Unsupported parametric gate in conditional: " + gateName);
        }
    }
    
    private Matrix createPhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        Complex phase = new Complex((float)Math.cos(angle), (float)Math.sin(angle));
        matrix.setElement(0, 0, phase);
        matrix.setElement(0, 1, new Complex(0, 0));
        matrix.setElement(1, 0, new Complex(0, 0));
        matrix.setElement(1, 1, phase);
        return matrix;
    }
    
    private Matrix createRelativePhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        Complex phase = new Complex((float)Math.cos(angle), (float)Math.sin(angle));
        matrix.setElement(0, 0, new Complex(1, 0));
        matrix.setElement(0, 1, new Complex(0, 0));
        matrix.setElement(1, 0, new Complex(0, 0));
        matrix.setElement(1, 1, phase);
        return matrix;
    }
    
    private Matrix createRxMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double halfAngle = angle / 2.0;
        double cosHalf = Math.cos(halfAngle);
        double sinHalf = Math.sin(halfAngle);
        
        matrix.setElement(0, 0, new Complex((float)cosHalf, 0f));
        matrix.setElement(0, 1, new Complex(0f, (float)(-sinHalf)));
        matrix.setElement(1, 0, new Complex(0f, (float)(-sinHalf)));
        matrix.setElement(1, 1, new Complex((float)cosHalf, 0f));
        return matrix;
    }
    
    private Matrix createRyMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double halfAngle = angle / 2.0;
        double cosHalf = Math.cos(halfAngle);
        double sinHalf = Math.sin(halfAngle);
        
        matrix.setElement(0, 0, new Complex((float)cosHalf, 0f));
        matrix.setElement(0, 1, new Complex((float)(-sinHalf), 0f));
        matrix.setElement(1, 0, new Complex((float)sinHalf, 0f));
        matrix.setElement(1, 1, new Complex((float)cosHalf, 0f));
        return matrix;
    }
    
    private Matrix createRzMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double halfAngle = angle / 2.0;
        Complex negPhase = new Complex((float)Math.cos(-halfAngle), (float)Math.sin(-halfAngle));
        Complex posPhase = new Complex((float)Math.cos(halfAngle), (float)Math.sin(halfAngle));
        
        matrix.setElement(0, 0, negPhase);
        matrix.setElement(0, 1, new Complex(0, 0));
        matrix.setElement(1, 0, new Complex(0, 0));
        matrix.setElement(1, 1, posPhase);
        return matrix;
    }
    
    public String getCondition() {
        return condition;
    }
    
    public List<String> getConditionalBody() {
        return conditionalBody;
    }
    
    public List<ConditionTerm> getParsedConditions() {
        return parsedConditions;
    }
    
    @Override
    public boolean isMeasurement() {
        return false;
    }
    
    public boolean isConditional() {
        return true;
    }
    
    @Override
    public String toString() {
        return String.format("L%d: IF %s (%d operations)", getLineNumber(), condition, conditionalBody.size());
    }
    
    /**
     * Override to return qubits used in conditional body for qubit count calculation
     */
    @Override
    public int[] getTargets() {
        // Parse all qubits used in the conditional body
        List<Integer> allQubits = new ArrayList<>();
        
        for (String line : conditionalBody) {
            line = line.trim();
            // Skip empty lines and end statements
            if (line.isEmpty() || line.matches("^end\\s*$")) continue;
            
            // Extract qubits from various gate patterns
            extractQubitsFromLine(line, allQubits);
        }
        
        // Convert to string format
        if (allQubits.isEmpty()) {
            return new int[0];
        }
        
        int[] result = new int[allQubits.size()];
        for (int i = 0; i < allQubits.size(); i++) {
            result[i] = allQubits.get(i);
        }
        return result;
    }
    
    /**
     * Extract qubit indices from a line of CLIQ code
     */
    private void extractQubitsFromLine(String line, List<Integer> qubits) {
        // Pattern to match qubit specifications like [0], [1], [0,1], etc.
        Pattern qubitPattern = Pattern.compile("\\[([0-9,\\s]+)\\]");
        Matcher matcher = qubitPattern.matcher(line);
        
        while (matcher.find()) {
            String qubitSpec = matcher.group(1);
            String[] parts = qubitSpec.split(",");
            
            for (String part : parts) {
                try {
                    int qubit = Integer.parseInt(part.trim());
                    if (!qubits.contains(qubit)) {
                        qubits.add(qubit);
                    }
                } catch (NumberFormatException e) {
                    // Ignore non-numeric parts
                }
            }
        }
    }
    
    /**
     * Inner class to represent a single condition term
     */
    public static class ConditionTerm {
        private final int qubitIndex;
        private final String operator;
        private final int expectedValue;
        private final String logicalOperator;
        
        public ConditionTerm(int qubitIndex, String operator, int expectedValue, String logicalOperator) {
            this.qubitIndex = qubitIndex;
            this.operator = operator;
            this.expectedValue = expectedValue;
            this.logicalOperator = logicalOperator;
        }
        
        public int getQubitIndex() { return qubitIndex; }
        public String getOperator() { return operator; }
        public int getExpectedValue() { return expectedValue; }
        public String getLogicalOperator() { return logicalOperator; }
        
        @Override
        public String toString() {
            return String.format("[%d] %s %d", qubitIndex, operator, expectedValue);
        }
    }
    
    // New: boolean expression AST + parser
    public static interface BoolNode {
        boolean evaluate(Map<Integer, Integer> measurementResults);
    }
    
    public static class TermNode implements BoolNode {
        private final int qubitIndex;
        private final String operator; // == or !=
        private final int expectedValue;
        
        TermNode(int qubitIndex, String operator, int expectedValue) {
            this.qubitIndex = qubitIndex;
            this.operator = operator;
            this.expectedValue = expectedValue;
        }
        
        @Override
        public boolean evaluate(Map<Integer, Integer> measurementResults) {
            Integer actual = measurementResults.getOrDefault(qubitIndex, 0);
            if ("==".equals(operator)) {
                return actual == expectedValue;
            } else if ("!=".equals(operator)) {
                return actual != expectedValue;
            }
            return false;
        }
    }
    
    public static class BinaryNode implements BoolNode {
        private final String op; // && or ||
        private final BoolNode left;
        private final BoolNode right;
        
        BinaryNode(String op, BoolNode left, BoolNode right) {
            this.op = op;
            this.left = left;
            this.right = right;
        }
        
        @Override
        public boolean evaluate(Map<Integer, Integer> measurementResults) {
            if ("&&".equals(op)) {
                return left.evaluate(measurementResults) && right.evaluate(measurementResults);
            } else if ("||".equals(op)) {
                return left.evaluate(measurementResults) || right.evaluate(measurementResults);
            }
            return false;
        }
    }
    
    public static class ConditionParser {
        private final String s;
        private int pos = 0;
        
        ConditionParser(String input) {
            this.s = input;
        }
        
        BoolNode parse() {
            BoolNode node = parseOr();
            skipWs();
            if (pos != s.length()) {
                throw new IllegalArgumentException("Unexpected token at position " + pos);
            }
            return node;
        }
        
        // or := and ( (|||or) and )*
        private BoolNode parseOr() {
            BoolNode node = parseAnd();
            while (true) {
                skipWs();
                if (matchLiteral("||") || matchWord("or")) {
                    String op = "||";
                    BoolNode right = parseAnd();
                    node = new BinaryNode(op, node, right);
                } else {
                    break;
                }
            }
            return node;
        }
        
        // and := primary ( (&&|and) primary )*
        private BoolNode parseAnd() {
            BoolNode node = parsePrimary();
            while (true) {
                skipWs();
                if (matchLiteral("&&") || matchWord("and")) {
                    String op = "&&";
                    BoolNode right = parsePrimary();
                    node = new BinaryNode(op, node, right);
                } else {
                    break;
                }
            }
            return node;
        }
        
        private BoolNode parsePrimary() {
            skipWs();
            if (peek('(')) {
                pos++; // consume '('
                BoolNode inner = parseOr();
                skipWs();
                expect(')');
                return inner;
            }
            return parseTerm();
        }
        
        // term := '[' INT ']' ( '==' | '!=' ) INT
        private BoolNode parseTerm() {
            skipWs();
            expect('[');
            int index = parseInt();
            skipWs();
            expect(']');
            skipWs();
            String op;
            if (matchLiteral("==")) {
                op = "==";
            } else if (matchLiteral("!=")) {
                op = "!=";
            } else {
                throw new IllegalArgumentException("Expected '==' or '!=' at position " + pos);
            }
            int expected = parseInt();
            return new TermNode(index, op, expected);
        }
        
        private int parseInt() {
            skipWs();
            int start = pos;
            while (pos < s.length() && Character.isDigit(s.charAt(pos))) {
                pos++;
            }
            if (start == pos) {
                throw new IllegalArgumentException("Expected integer at position " + pos);
            }
            return Integer.parseInt(s.substring(start, pos));
        }
        
        private void expect(char c) {
            if (pos >= s.length() || s.charAt(pos) != c) {
                throw new IllegalArgumentException("Expected '" + c + "' at position " + pos);
            }
            pos++;
        }
        
        private boolean peek(char c) {
            return pos < s.length() && s.charAt(pos) == c;
        }
        
        private boolean matchLiteral(String lit) {
            skipWs();
            if (s.regionMatches(pos, lit, 0, lit.length())) {
                pos += lit.length();
                return true;
            }
            return false;
        }
        
        private boolean matchWord(String word) {
            skipWs();
            int end = pos + word.length();
            if (end <= s.length() && s.substring(pos, end).equalsIgnoreCase(word)) {
                // ensure word boundary
                if ((pos == 0 || !Character.isLetterOrDigit(chAt(pos - 1))) &&
                    (end == s.length() || !Character.isLetterOrDigit(chAt(end)))) {
                    pos = end;
                    return true;
                }
            }
            return false;
        }
        
        private char chAt(int i) {
            return s.charAt(i);
        }
        
        private void skipWs() {
            while (pos < s.length() && Character.isWhitespace(s.charAt(pos))) pos++;
        }
    }
}
