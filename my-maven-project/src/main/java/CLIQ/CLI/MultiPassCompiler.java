package CLIQ.CLI;

import Engine.*;
import java.io.File;
import java.nio.file.Files;
import java.util.*;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Multi-Pass Compiler for CLIQ
 * 
 * This compiler processes CLIQ code in multiple passes to ensure proper
 * resolution of variables, expressions, and complex arithmetic operations.
 * 
 * Pass 1: Parse and store all DEFINE statements and MATRIX definitions
 * Pass 2: Simple variable substitutions
 * Pass 3: Range expressions and array indexing
 * Pass 4: Macro expansion
 * Pass 5: Arithmetic expressions
 * Pass 6: Control structures (if, for, while)
 * Pass 7: Final compilation to quantum operations
 */
public class MultiPassCompiler {
    private final List<String> originalLines;
    private final Map<String, String> definitions = new LinkedHashMap<>();
    private final Map<String, MacroDefinition> macros = new LinkedHashMap<>();
    private final Map<String, Matrix> customMatrices = new LinkedHashMap<>();
    private final List<GateOperation> operations = new ArrayList<>();
    
    // Track array sizes for dynamic indexing
    private final Map<String, Integer> arraySizes = new HashMap<>();
    
    // Intermediate representations
    private List<String> currentLines;
    
    private static final int MAX_PASSES = 15; // Increased to handle complex cases
    
    public MultiPassCompiler(File cliqFile) throws Exception {
        this.originalLines = Files.readAllLines(cliqFile.toPath());
        // Initialize mathlib for parsing
        new Mathlib();
    }
    
    public Circuit compile() throws Exception {
        System.out.println("Starting multi-pass compilation...");
        
        // Initialize with original lines
        currentLines = new ArrayList<>(originalLines);
        
        int passCount = 0;
        boolean hasChanges = true;
        
        while (hasChanges && passCount < MAX_PASSES) {
            passCount++;
            System.out.println("=== Pass " + passCount + " ===");
            
            hasChanges = false;
            
            // Pass 1: Parse DEFINE statements and MATRIX definitions
            if (passCount == 1) {
                hasChanges = processDefineStatements();
                continue;
            }
            
            // Pass 2: Simple variable substitutions
            if (passCount == 2) {
                hasChanges = processSimpleSubstitutions();
                continue;
            }
            
            // Pass 3: Range expressions and array indexing
            if (passCount == 3) {
                hasChanges = processRangeExpressions();
                continue;
            }
            
            // Pass 4: Macro expansion
            if (passCount == 4) {
                hasChanges = processMacroExpansion();
                continue;
            }
            
            // Pass 5: Arithmetic expressions
            if (passCount == 5) {
                hasChanges = processArithmeticExpressions();
                continue;
            }
            
            // Pass 6: Control structures
            if (passCount == 6) {
                hasChanges = processControlStructures();
                continue;
            }
            
            // Pass 7+: Final compilation and optimization
            if (passCount >= 7) {
                hasChanges = processFinalCompilation();
                if (!hasChanges) {
                    break; // No more changes, compilation complete
                }
            }
        }
        
        if (passCount >= MAX_PASSES) {
            System.out.println("Warning: Maximum passes reached. Compilation may be incomplete.");
        }
        
        System.out.println("Compilation completed in " + passCount + " passes.");
        
        // Create and return the final circuit
        int qubitCount = calculateQubitCount(operations);
        return new Circuit(operations, customMatrices, qubitCount);
    }
    
    /**
     * Pass 1: Process DEFINE statements and MATRIX definitions
     */
    private boolean processDefineStatements() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        Pattern definePattern = Pattern.compile("^DEFINE\\s+([a-zA-Z_][a-zA-Z0-9_]*)\\s*=\\s*(.+)\\s*$");
        Pattern matrixPattern = Pattern.compile("^MATRIX:\\s*([a-zA-Z_][a-zA-Z0-9_]*)\\s*=\\s*(\\[.*)");
        
        for (String line : currentLines) {
            String trimmedLine = line.trim();
            
            // Skip empty lines and comments
            if (trimmedLine.isEmpty() || trimmedLine.startsWith("#")) {
                newLines.add(line);
                continue;
            }
            
            // Check for DEFINE statement
            Matcher defineMatcher = definePattern.matcher(trimmedLine);
            if (defineMatcher.matches()) {
                String key = defineMatcher.group(1).trim();
                String value = defineMatcher.group(2).trim();
                definitions.put(key, value);
                System.out.println("Pass 1: Defined '" + key + "' = '" + value + "'");
                hasChanges = true;
                // Don't add DEFINE lines to the output - they're processed
                continue;
            }
            
            // Check for MATRIX definition
            Matcher matrixMatcher = matrixPattern.matcher(trimmedLine);
            if (matrixMatcher.matches()) {
                String matrixName = matrixMatcher.group(1).trim();
                String matrixContent = matrixMatcher.group(2).trim();
                try {
                    Matrix matrix = parseComplexMatrix(matrixContent);
                    customMatrices.put(matrixName, matrix);
                    System.out.println("Pass 1: Defined matrix '" + matrixName + "'");
                    hasChanges = true;
                    // Don't add MATRIX lines to the output - they're processed
                    continue;
                } catch (Exception e) {
                    System.err.println("Error parsing matrix '" + matrixName + "': " + e.getMessage());
                }
            }
            
            // Keep other lines as-is
            newLines.add(line);
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 2: Simple variable substitutions
     */
    private boolean processSimpleSubstitutions() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        for (String line : currentLines) {
            String processedLine = applySimpleSubstitutions(line);
            if (!processedLine.equals(line)) {
                hasChanges = true;
                System.out.println("Pass 2: " + line + " -> " + processedLine);
            }
            newLines.add(processedLine);
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 3: Range expressions and array indexing
     */
    private boolean processRangeExpressions() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        for (String line : currentLines) {
            String processedLine = processRangeAndArrayExpressions(line);
            if (!processedLine.equals(line)) {
                hasChanges = true;
                System.out.println("Pass 3: " + line + " -> " + processedLine);
            }
            newLines.add(processedLine);
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 4: Macro expansion
     */
    private boolean processMacroExpansion() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        // First, collect macro definitions
        Pattern macroStartPattern = Pattern.compile("^MACRO\\s+([a-zA-Z_][a-zA-Z0-9_]*)\\s*\\[(.*?)\\]:\\s*$");
        Pattern macroEndPattern = Pattern.compile("^end\\s*$");
        
        int i = 0;
        while (i < currentLines.size()) {
            String line = currentLines.get(i).trim();
            
            // Check for macro definition
            Matcher macroStartMatcher = macroStartPattern.matcher(line);
            if (macroStartMatcher.matches()) {
                String macroName = macroStartMatcher.group(1).trim();
                String parameters = macroStartMatcher.group(2).trim();
                
                // Parse parameters
                List<String> paramList = new ArrayList<>();
                if (!parameters.isEmpty()) {
                    for (String param : parameters.split(",")) {
                        paramList.add(param.trim());
                    }
                }
                
                // Collect macro body
                List<String> macroBody = new ArrayList<>();
                i++; // Move to next line
                while (i < currentLines.size()) {
                    String bodyLine = currentLines.get(i);
                    if (macroEndPattern.matcher(bodyLine.trim()).matches()) {
                        break;
                    }
                    macroBody.add(bodyLine);
                    i++;
                }
                
                // Store macro definition
                macros.put(macroName, new MacroDefinition(macroName, paramList, macroBody));
                System.out.println("Pass 4: Defined macro '" + macroName + "' with " + paramList.size() + " parameters");
                hasChanges = true;
                i++; // Move past 'end'
                continue;
            }
            
            // Check for macro invocation
            Pattern macroInvokePattern = Pattern.compile("^([a-zA-Z_][a-zA-Z0-9_]*)\\s*\\[(.*?)\\]\\s*$");
            Matcher macroInvokeMatcher = macroInvokePattern.matcher(line);
            if (macroInvokeMatcher.matches()) {
                String macroName = macroInvokeMatcher.group(1).trim();
                String arguments = macroInvokeMatcher.group(2).trim();
                
                if (macros.containsKey(macroName)) {
                    MacroDefinition def = macros.get(macroName);
                    List<String> expanded = def.expand(arguments);
                    
                    // Add expanded lines
                    newLines.addAll(expanded);
                    System.out.println("Pass 4: Expanded macro '" + macroName + "' into " + expanded.size() + " lines");
                    hasChanges = true;
                    i++;
                    continue;
                }
            }
            
            // Keep other lines as-is
            newLines.add(currentLines.get(i));
            i++;
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 5: Arithmetic expressions
     */
    private boolean processArithmeticExpressions() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        for (String line : currentLines) {
            String processedLine = processArithmeticExpressions(line);
            if (!processedLine.equals(line)) {
                hasChanges = true;
                System.out.println("Pass 5: " + line + " -> " + processedLine);
            }
            newLines.add(processedLine);
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 6: Control structures
     */
    private boolean processControlStructures() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        Pattern forLoopPattern = Pattern.compile("^for\\s*\\[([^\\]]+)\\]:\\s*$");
        Pattern whileLoopPattern = Pattern.compile("^while\\s+(.+?):\\s*$");
        Pattern ifPattern = Pattern.compile("^if\\s+(.+?):\\s*$");
        Pattern endPattern = Pattern.compile("^end\\s*$");
        
        int i = 0;
        while (i < currentLines.size()) {
            String line = currentLines.get(i).trim();
            
            // Check for for loop
            Matcher forMatcher = forLoopPattern.matcher(line);
            if (forMatcher.matches()) {
                String iterable = forMatcher.group(1).trim();
                List<String> expanded = expandForLoop(iterable, i);
                newLines.addAll(expanded);
                hasChanges = true;
                i = findEndOfBlock(i) + 1;
                continue;
            }
            
            // Check for while loop
            Matcher whileMatcher = whileLoopPattern.matcher(line);
            if (whileMatcher.matches()) {
                String condition = whileMatcher.group(1).trim();
                List<String> expanded = expandWhileLoop(condition, i);
                newLines.addAll(expanded);
                hasChanges = true;
                i = findEndOfBlock(i) + 1;
                continue;
            }
            
            // Check for if statement
            Matcher ifMatcher = ifPattern.matcher(line);
            if (ifMatcher.matches()) {
                String condition = ifMatcher.group(1).trim();
                List<String> expanded = expandIfStatement(condition, i);
                newLines.addAll(expanded);
                hasChanges = true;
                i = findEndOfBlock(i) + 1;
                continue;
            }
            
            // Keep other lines as-is
            newLines.add(currentLines.get(i));
            i++;
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    /**
     * Pass 7+: Final compilation
     */
    private boolean processFinalCompilation() {
        boolean hasChanges = false;
        List<String> newLines = new ArrayList<>();
        
        for (String line : currentLines) {
            String trimmedLine = line.trim();
            
            // Skip empty lines and comments
            if (trimmedLine.isEmpty() || trimmedLine.startsWith("#")) {
                continue;
            }
            
            // Skip control structure keywords that should have been processed
            if (trimmedLine.startsWith("for ") || trimmedLine.startsWith("while ") || 
                trimmedLine.startsWith("if ") || trimmedLine.equals("end")) {
                continue;
            }
            
            // Try to parse as quantum operation
            try {
                GateOperation operation = parseQuantumOperation(line);
                if (operation != null) {
                    operations.add(operation);
                    hasChanges = true;
                    System.out.println("Pass 7+: Parsed operation: " + operation);
                } else {
                    newLines.add(line); // Keep unparsed lines
                }
            } catch (Exception e) {
                System.err.println("Error parsing line: " + line + " - " + e.getMessage());
                newLines.add(line); // Keep problematic lines
            }
        }
        
        currentLines = newLines;
        return hasChanges;
    }
    
    private String applySimpleSubstitutions(String line) {
        String result = line;
        
        // Apply definitions with word boundary matching
        for (Map.Entry<String, String> entry : definitions.entrySet()) {
            String key = entry.getKey();
            String value = entry.getValue();
            
            if (key.matches("[a-zA-Z_][a-zA-Z0-9_]*")) {
                result = result.replaceAll("\\b" + Pattern.quote(key) + "\\b", Matcher.quoteReplacement(value));
            } else {
                result = result.replace(key, value);
            }
        }
        
        return result;
    }
    
    private String processRangeAndArrayExpressions(String line) {
        // Handle range expressions like range(5)
        Pattern rangePattern = Pattern.compile("range\\(([^)]+)\\)");
        Matcher rangeMatcher = rangePattern.matcher(line);
        String result = line;
        
        while (rangeMatcher.find()) {
            String rangeContent = rangeMatcher.group(1);
            String expandedRange = expandRangeExpression(rangeContent);
            result = result.replace(rangeMatcher.group(), expandedRange);
            
            // Track array size for dynamic indexing
            String[] parts = expandedRange.split(",");
            arraySizes.put("range(" + rangeContent + ")", parts.length);
        }
        
        // Handle array indexing like [end], [end-1], etc.
        result = processArrayIndexing(result);
        
        return result;
    }
    
    private String expandRangeExpression(String rangeContent) {
        String[] parts = rangeContent.split(",");
        if (parts.length == 1) {
            // range(n) -> 0,1,2,...,n-1
            int end = Integer.parseInt(parts[0].trim());
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < end; i++) {
                if (i > 0) sb.append(",");
                sb.append(i);
            }
            return sb.toString();
        } else if (parts.length == 2) {
            // range(start,end) -> start,start+1,...,end-1
            int start = Integer.parseInt(parts[0].trim());
            int end = Integer.parseInt(parts[1].trim());
            StringBuilder sb = new StringBuilder();
            for (int i = start; i < end; i++) {
                if (i > start) sb.append(",");
                sb.append(i);
            }
            return sb.toString();
        }
        return rangeContent; // Return as-is if not recognized
    }
    
    private String processArrayIndexing(String line) {
        // Pattern to match IDENTIFIER[index] where index can be a number, -1, or 'end'
        Pattern indexPattern = Pattern.compile("\\b([a-zA-Z_][a-zA-Z0-9_]*)\\[([^\\]]+)\\]");
        Matcher matcher = indexPattern.matcher(line);
        StringBuffer result = new StringBuffer();
        
        while (matcher.find()) {
            String identifier = matcher.group(1);
            String index = matcher.group(2).trim();
            
            // Check if the identifier is defined
            if (definitions.containsKey(identifier)) {
                String identifierValue = definitions.get(identifier);
                
                try {
                    // Try to extract the index from the range
                    String extractedValue = extractIndexFromRange(identifierValue, index);
                    
                    // Replace with the extracted value
                    matcher.appendReplacement(result, extractedValue);
                } catch (Exception e) {
                    // If extraction fails, keep the original expression
                    matcher.appendReplacement(result, matcher.group(0));
                }
            } else {
                // Identifier not found, keep the original expression
                matcher.appendReplacement(result, matcher.group(0));
            }
        }
        matcher.appendTail(result);
        
        return result.toString();
    }
    
    private String extractIndexFromRange(String rangeValue, String index) throws Exception {
        // Parse the range value to get the array
        String[] elements = rangeValue.split(",");
        int arraySize = elements.length;
        
        // Parse the index
        int parsedIndex = parseIndex(index, arraySize);
        
        if (parsedIndex >= 0 && parsedIndex < arraySize) {
            return elements[parsedIndex].trim();
        } else {
            throw new Exception("Index " + parsedIndex + " out of bounds for array of size " + arraySize);
        }
    }
    
    private int parseIndex(String index, int rangeSize) throws Exception {
        index = index.trim().toLowerCase();
        
        if (index.equals("-1") || index.equals("end")) {
            return rangeSize - 1; // Last index
        }
        
        try {
            int parsedIndex = Integer.parseInt(index);
            if (parsedIndex < 0) {
                // Convert negative index to positive (e.g., -2 in range(4) = 2)
                return rangeSize + parsedIndex;
            }
            return parsedIndex;
        } catch (NumberFormatException e) {
            throw new Exception("Invalid index format: " + index);
        }
    }
    
    private String processArithmeticExpressions(String line) {
        // Find arithmetic expressions in brackets and evaluate them
        Pattern arithmeticPattern = Pattern.compile("\\[([^\\]]*[+\\-*/][^\\]]*)\\]");
        Matcher arithmeticMatcher = arithmeticPattern.matcher(line);
        StringBuffer sb = new StringBuffer();
        
        while (arithmeticMatcher.find()) {
            String expression = arithmeticMatcher.group(1);
            String result = evaluateArithmeticExpression(expression);
            arithmeticMatcher.appendReplacement(sb, "[" + result + "]");
        }
        arithmeticMatcher.appendTail(sb);
        
        return sb.toString();
    }
    
    private String evaluateArithmeticExpression(String expression) {
        try {
            expression = expression.trim();
            
            // Handle simple arithmetic operations
            if (expression.contains("-")) {
                String[] parts = expression.split("-");
                if (parts.length == 2) {
                    String left = parts[0].trim();
                    String right = parts[1].trim();
                    
                    // Handle "end-1" case
                    if (left.equals("end")) {
                        left = "4"; // Default, should be dynamic based on context
                    }
                    
                    int leftVal = Integer.parseInt(left);
                    int rightVal = Integer.parseInt(right);
                    return String.valueOf(leftVal - rightVal);
                }
            }
            
            if (expression.contains("+")) {
                String[] parts = expression.split("\\+");
                if (parts.length == 2) {
                    String left = parts[0].trim();
                    String right = parts[1].trim();
                    
                    if (left.equals("end")) {
                        left = "4"; // Default, should be dynamic based on context
                    }
                    
                    int leftVal = Integer.parseInt(left);
                    int rightVal = Integer.parseInt(right);
                    return String.valueOf(leftVal + rightVal);
                }
            }
            
            return expression; // Return as-is if not recognized
        } catch (Exception e) {
            return expression; // Return as-is if evaluation fails
        }
    }
    
    private List<String> expandForLoop(String iterable, int startIndex) {
        List<String> expanded = new ArrayList<>();
        
        try {
            List<String> values = parseIterableValues(iterable);
            List<String> loopBody = extractBlockBody(startIndex);
            
            for (String value : values) {
                for (String bodyLine : loopBody) {
                    // Replace loop variable if present
                    String expandedLine = bodyLine.replaceAll("\\bITER\\b", value);
                    expanded.add(expandedLine);
                }
            }
        } catch (Exception e) {
            System.err.println("Error expanding for loop: " + e.getMessage());
        }
        
        return expanded;
    }
    
    private List<String> expandWhileLoop(String condition, int startIndex) {
        // For now, just return the body once - full while loop expansion is complex
        return extractBlockBody(startIndex);
    }
    
    private List<String> expandIfStatement(String condition, int startIndex) {
        // For now, just return the body - full conditional expansion is complex
        return extractBlockBody(startIndex);
    }
    
    private List<String> parseIterableValues(String iterable) throws Exception {
        List<String> values = new ArrayList<>();
        
        // Handle simple number ranges
        if (iterable.matches("\\d+")) {
            int count = Integer.parseInt(iterable);
            for (int i = 0; i < count; i++) {
                values.add(String.valueOf(i));
            }
        } else if (iterable.contains(",")) {
            // Handle comma-separated values
            for (String value : iterable.split(",")) {
                values.add(value.trim());
            }
        } else {
            // Try to evaluate as an expression
            try {
                int result = Integer.parseInt(iterable);
                values.add(String.valueOf(result));
            } catch (NumberFormatException e) {
                throw new Exception("Cannot parse iterable: " + iterable);
            }
        }
        
        return values;
    }
    
    private List<String> extractBlockBody(int startIndex) {
        List<String> body = new ArrayList<>();
        int nestedLevel = 0;
        
        for (int i = startIndex + 1; i < currentLines.size(); i++) {
            String line = currentLines.get(i).trim();
            
            if (line.startsWith("for ") || line.startsWith("while ") || line.startsWith("if ")) {
                nestedLevel++;
            } else if (line.equals("end")) {
                if (nestedLevel == 0) {
                    break;
                }
                nestedLevel--;
            }
            
            body.add(currentLines.get(i));
        }
        
        return body;
    }
    
    private int findEndOfBlock(int startIndex) {
        int nestedLevel = 0;
        
        for (int i = startIndex + 1; i < currentLines.size(); i++) {
            String line = currentLines.get(i).trim();
            
            if (line.startsWith("for ") || line.startsWith("while ") || line.startsWith("if ")) {
                nestedLevel++;
            } else if (line.equals("end")) {
                if (nestedLevel == 0) {
                    return i;
                }
                nestedLevel--;
            }
        }
        
        return currentLines.size() - 1;
    }
    
    private GateOperation parseQuantumOperation(String line) throws Exception {
        // This is a simplified version - in practice, you'd want to reuse the existing parser logic
        Pattern operationPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
        Pattern measureKeywordPattern = Pattern.compile("^MEASURE\\s+(\\[.*?\\])\\s*$", Pattern.CASE_INSENSITIVE);
        
        Matcher measureKeywordMatcher = measureKeywordPattern.matcher(line);
        if (measureKeywordMatcher.matches()) {
            // Handle measurement operation using MEASURE keyword
            String targets = measureKeywordMatcher.group(1).trim();
            return new GateOperation("MEASUREMENT", null, targets, -1);
        }
        
        Matcher operationMatcher = operationPattern.matcher(line);
        if (operationMatcher.matches()) {
            // Handle regular quantum operation
            return null; // Placeholder
        }
        
        return null; // Not a quantum operation
    }
    
    private Matrix parseComplexMatrix(String matrixStr) throws Exception {
        // Simplified matrix parsing - in practice, reuse existing parser logic
        return new Matrix(2, 2); // Placeholder
    }
    
    private int calculateQubitCount(List<GateOperation> operations) {
        // Simplified qubit count calculation
        return 5; // Placeholder
    }
    
    private static class MacroDefinition {
        private final String name;
        private final List<String> parameters;
        private final List<String> body;
        
        public MacroDefinition(String name, List<String> parameters, List<String> body) {
            this.name = name;
            this.parameters = parameters;
            this.body = body;
        }
        
        public List<String> expand(String arguments) {
            List<String> expanded = new ArrayList<>();
            
            // Parse arguments
            List<String> args = new ArrayList<>();
            if (!arguments.isEmpty()) {
                for (String arg : arguments.split(",")) {
                    args.add(arg.trim());
                }
            }
            
            // Create parameter mapping
            Map<String, String> paramMap = new HashMap<>();
            for (int i = 0; i < Math.min(parameters.size(), args.size()); i++) {
                paramMap.put(parameters.get(i), args.get(i));
            }
            
            // Substitute parameters in body
            for (String bodyLine : body) {
                String expandedLine = bodyLine;
                for (Map.Entry<String, String> entry : paramMap.entrySet()) {
                    String param = entry.getKey();
                    String value = entry.getValue();
                    expandedLine = expandedLine.replaceAll("\\b" + Pattern.quote(param) + "\\b", 
                                                          Matcher.quoteReplacement(value));
                }
                expanded.add(expandedLine);
            }
            
            return expanded;
        }
    }
} 