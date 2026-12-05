package CLIQ.CLI;

import Engine.Matrix;
import Engine.ExpressionParser;
import Engine.MathlibEvent;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class WhileOperation extends GateOperation {
    private final String condition;
    private final List<String> bodyLines;
    private final int maxIterations;

    // Reuse ConditionalOperation's boolean AST types via composition to avoid duplication
    private final ConditionalOperation.BoolNode conditionAst;

    public WhileOperation(String condition, List<String> bodyLines, int lineNumber, int maxIterations) {
        super("WHILE", "[]", "[]", lineNumber);
        this.condition = condition;
        this.bodyLines = new ArrayList<>(bodyLines);
        this.maxIterations = Math.max(1, maxIterations);
        this.conditionAst = parseConditionAst(condition);
    }

    public String getCondition() {
        return condition;
    }

    public List<String> getBodyLines() {
        return bodyLines;
    }

    public int getMaxIterations() {
        return maxIterations;
    }

    @Override
    public boolean isWhile() {
        return true;
    }

    @Override
    public String toString() {
        return String.format("L%d: WHILE %s (%d lines)", getLineNumber(), condition, bodyLines.size());
    }

    public boolean evaluateCondition(Map<Integer, Integer> measurementResults) {
        if (conditionAst == null) {
            return false;
        }
        return conditionAst.evaluate(measurementResults);
    }

    public List<GateOperation> getBodyOperations(Map<String, Matrix> customMatrices) throws Exception {
        List<GateOperation> operations = new ArrayList<>();

        int i = 0;
        while (i < bodyLines.size()) {
            String line = bodyLines.get(i).trim();
            int lineNumber = getLineNumber() + i + 1;
            if (line.isEmpty() || line.startsWith("#") || line.matches("^end\\s*$")) {
                i++;
                continue;
            }

            // Nested if
            Pattern conditionalStartPattern = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$");
            Matcher conditionalStartMatcher = conditionalStartPattern.matcher(line);
            if (conditionalStartMatcher.matches()) {
                String nestedCondition = conditionalStartMatcher.group(1).trim();
                List<String> nestedBody = extractNestedBlockFromList(bodyLines, i);
                operations.add(new ConditionalOperation(nestedCondition, nestedBody, lineNumber));
                i += nestedBody.size() + 2; // skip if + body + end
                continue;
            }

            // Nested for
            Pattern forLoopStartPattern = Pattern.compile("^for\\s*\\[\\s*(\\d+)\\s*\\]\\s*:\\s*$");
            Matcher forLoopStartMatcher = forLoopStartPattern.matcher(line);
            if (forLoopStartMatcher.matches()) {
                int iterations = Integer.parseInt(forLoopStartMatcher.group(1));
                List<String> nestedLoopBody = extractNestedBlockFromList(bodyLines, i);
                for (int iter = 0; iter < iterations; iter++) {
                    operations.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, lineNumber + iter));
                    operations.addAll(expandLoopBody(nestedLoopBody, lineNumber + iter, customMatrices));
                }
                i += nestedLoopBody.size() + 2;
                continue;
            }

            // Nested while
            Pattern whileStartPattern = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
            Matcher whileStartMatcher = whileStartPattern.matcher(line);
            if (whileStartMatcher.matches()) {
                String nestedCond = whileStartMatcher.group(1).trim();
                List<String> nestedWhileBody = extractNestedBlockFromList(bodyLines, i);
                operations.add(new WhileOperation(nestedCond, nestedWhileBody, lineNumber, this.maxIterations));
                i += nestedWhileBody.size() + 2;
                continue;
            }



            // Measurement using MEASURE keyword
            Pattern measureKeywordPattern = Pattern.compile("^MEASURE\\s+(\\[.*?\\])\\s*$", Pattern.CASE_INSENSITIVE);
            Matcher measureKeywordMatcher = measureKeywordPattern.matcher(line);
            if (measureKeywordMatcher.matches()) {
                String targets = measureKeywordMatcher.group(1).trim();
                operations.add(new GateOperation("MEASUREMENT", null, targets, lineNumber));
                i++;
                continue;
            }

            // Parametric
            Pattern parametricGatePattern = Pattern.compile("^([A-Za-z]+)\\(([^)]+)\\)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
            Matcher parametricMatcher = parametricGatePattern.matcher(line);
            if (parametricMatcher.matches()) {
                String gateName = parametricMatcher.group(1).trim();
                String angleExpr = parametricMatcher.group(2).trim();
                String controls = parametricMatcher.group(3).trim();
                String targets = parametricMatcher.group(4).trim();
                double angleRadians = AngleParser.parseAngle(angleExpr);
                Matrix gateMatrix = createParametricGateMatrix(gateName, angleRadians);
                String uniqueGateName = gateName + "_while_" + lineNumber + "_" +
                    AngleParser.formatAngle(angleRadians).replace("/", "div").replace("*", "mul").replace("-", "neg");
                customMatrices.put(uniqueGateName, gateMatrix);
                ExpressionParser.fireMathlibEvent(uniqueGateName, null, "current circuit", gateMatrix, MathlibEvent.ADD);
                operations.add(new GateOperation(uniqueGateName, controls, targets, lineNumber));
                i++;
                continue;
            }

            // Regular op with two brackets
            Pattern operationPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
            Matcher operationMatcher = operationPattern.matcher(line);
            if (operationMatcher.matches()) {
                String gateName = operationMatcher.group(1).trim();
                String controls = operationMatcher.group(2).trim();
                String targets = operationMatcher.group(3).trim();
                operations.add(new GateOperation(gateName, controls, targets, lineNumber));
                i++;
                continue;
            }

            // Single bracket -> targets
            Pattern singleBracketPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*$");
            Matcher singleBracketMatcher = singleBracketPattern.matcher(line);
            if (singleBracketMatcher.matches()) {
                String gateName = singleBracketMatcher.group(1).trim();
                String targets = singleBracketMatcher.group(2).trim();
                operations.add(new GateOperation(gateName, "[]", targets, lineNumber));
                i++;
                continue;
            }

            // Unrecognized -> skip
            i++;
        }

        return operations;
    }

    private List<String> extractNestedBlockFromList(List<String> body, int startIndex) {
        List<String> nestedBlock = new ArrayList<>();
        int nestedLevel = 0;
        for (int i = startIndex + 1; i < body.size(); i++) {
            String l = body.get(i).trim();
            if (l.matches("^if\\s+.*:\\s*$") || l.matches("^for\\s*\\[.*\\]\\s*:\\s*$") || l.matches("^while\\s+.*:\\s*$")) {
                nestedLevel++;
            }
            if (l.matches("^end\\s*$")) {
                if (nestedLevel == 0) {
                    break;
                } else {
                    nestedLevel--;
                }
            }
            nestedBlock.add(l);
        }
        return nestedBlock;
    }

    private List<GateOperation> expandLoopBody(List<String> loopBody, int baseLineNumber, Map<String, Matrix> customMatrices) throws Exception {
        // Reuse ConditionalOperation's expand logic by a minimal inline copy (kept small)
        List<GateOperation> ops = new ArrayList<>();
        for (int i = 0; i < loopBody.size(); i++) {
            String line = loopBody.get(i).trim();
            int lineNumber = baseLineNumber + i;
            if (line.isEmpty() || line.startsWith("#") || line.matches("^end\\s*$")) continue;

            Matcher condStart = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$").matcher(line);
            if (condStart.matches()) {
                String nestedCondition = condStart.group(1).trim();
                List<String> nestedBody = extractNestedBlockFromList(loopBody, i);
                ops.add(new ConditionalOperation(nestedCondition, nestedBody, lineNumber));
                i += nestedBody.size() + 1;
                continue;
            }

            Matcher forStart = Pattern.compile("^for\\s*\\[\\s*(\\d+)\\s*\\]\\s*:\\s*$").matcher(line);
            if (forStart.matches()) {
                int iterations = Integer.parseInt(forStart.group(1));
                List<String> nestedLoopBody = extractNestedBlockFromList(loopBody, i);
                for (int iter = 0; iter < iterations; iter++) {
                    ops.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, lineNumber + iter));
                    ops.addAll(expandLoopBody(nestedLoopBody, lineNumber + iter, customMatrices));
                }
                i += nestedLoopBody.size() + 1;
                continue;
            }

            Matcher whileStart = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE).matcher(line);
            if (whileStart.matches()) {
                String nestedCond = whileStart.group(1).trim();
                List<String> nestedWhileBody = extractNestedBlockFromList(loopBody, i);
                ops.add(new WhileOperation(nestedCond, nestedWhileBody, lineNumber, this.maxIterations));
                i += nestedWhileBody.size() + 1;
                continue;
            }

            // Fallbacks mirror getBodyOperations

            // Measurement using MEASURE keyword
            Matcher measKeyword = Pattern.compile("^MEASURE\\s+(\\[.*?\\])\\s*$", Pattern.CASE_INSENSITIVE).matcher(line);
            if (measKeyword.matches()) {
                String targets = measKeyword.group(1).trim();
                ops.add(new GateOperation("MEASUREMENT", null, targets, lineNumber));
                continue;
            }
            Matcher param = Pattern.compile("^([A-Za-z]+)\\(([^)]+)\\)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (param.matches()) {
                String gateName = param.group(1).trim();
                String angleExpr = param.group(2).trim();
                String controls = param.group(3).trim();
                String targets = param.group(4).trim();
                double angleRadians = AngleParser.parseAngle(angleExpr);
                Matrix m = createParametricGateMatrix(gateName, angleRadians);
                String unique = gateName + "_while_" + lineNumber + "_" + AngleParser.formatAngle(angleRadians).replace("/","div").replace("*","mul").replace("-","neg");
                customMatrices.put(unique, m);
                ExpressionParser.fireMathlibEvent(unique, null, "current circuit", m, MathlibEvent.ADD);
                ops.add(new GateOperation(unique, controls, targets, lineNumber));
                continue;
            }
            Matcher op2 = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (op2.matches()) {
                String gateName = op2.group(1).trim();
                String controls = op2.group(2).trim();
                String targets = op2.group(3).trim();
                ops.add(new GateOperation(gateName, controls, targets, lineNumber));
                continue;
            }
            Matcher one = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (one.matches()) {
                String gateName = one.group(1).trim();
                String targets = one.group(2).trim();
                ops.add(new GateOperation(gateName, "[]", targets, lineNumber));
            }
        }
        return ops;
    }

    // Borrow parametric creators from parser via small static helpers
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
                throw new Exception("Unsupported parametric gate in while: " + gateName);
        }
    }

    private Matrix createPhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        Engine.Complex phase = new Engine.Complex((float)Math.cos(angle), (float)Math.sin(angle));
        matrix.setElement(0, 0, phase);
        matrix.setElement(0, 1, new Engine.Complex(0, 0));
        matrix.setElement(1, 0, new Engine.Complex(0, 0));
        matrix.setElement(1, 1, phase);
        return matrix;
    }

    private Matrix createRelativePhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        Engine.Complex phase = new Engine.Complex((float)Math.cos(angle), (float)Math.sin(angle));
        matrix.setElement(0, 0, new Engine.Complex(1, 0));
        matrix.setElement(0, 1, new Engine.Complex(0, 0));
        matrix.setElement(1, 0, new Engine.Complex(0, 0));
        matrix.setElement(1, 1, phase);
        return matrix;
    }

    private Matrix createRxMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double half = angle / 2.0;
        matrix.setElement(0, 0, new Engine.Complex((float)Math.cos(half), 0f));
        matrix.setElement(0, 1, new Engine.Complex(0f, (float)(-Math.sin(half))));
        matrix.setElement(1, 0, new Engine.Complex(0f, (float)(-Math.sin(half))));
        matrix.setElement(1, 1, new Engine.Complex((float)Math.cos(half), 0f));
        return matrix;
    }

    private Matrix createRyMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double half = angle / 2.0;
        matrix.setElement(0, 0, new Engine.Complex((float)Math.cos(half), 0f));
        matrix.setElement(0, 1, new Engine.Complex((float)(-Math.sin(half)), 0f));
        matrix.setElement(1, 0, new Engine.Complex((float)Math.sin(half), 0f));
        matrix.setElement(1, 1, new Engine.Complex((float)Math.cos(half), 0f));
        return matrix;
    }

    private Matrix createRzMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        double half = angle / 2.0;
        Engine.Complex neg = new Engine.Complex((float)Math.cos(-half), (float)Math.sin(-half));
        Engine.Complex pos = new Engine.Complex((float)Math.cos(half), (float)Math.sin(half));
        matrix.setElement(0, 0, neg);
        matrix.setElement(0, 1, new Engine.Complex(0, 0));
        matrix.setElement(1, 0, new Engine.Complex(0, 0));
        matrix.setElement(1, 1, pos);
        return matrix;
    }

    // Minimal adapter: reuse ConditionalOperation's AST parser
    private ConditionalOperation.BoolNode parseConditionAst(String text) {
        try {
            java.lang.reflect.Constructor<?> ctor = Class.forName("CLIQ.CLI.ConditionalOperation$ConditionParser").getDeclaredConstructor(String.class);
            ctor.setAccessible(true);
            Object parser = ctor.newInstance(text);
            java.lang.reflect.Method parse = parser.getClass().getDeclaredMethod("parse");
            parse.setAccessible(true);
            return (ConditionalOperation.BoolNode) parse.invoke(parser);
        } catch (Exception e) {
            return null;
        }
    }
} 