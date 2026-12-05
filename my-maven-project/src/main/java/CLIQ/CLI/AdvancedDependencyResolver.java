package CLIQ.CLI;

import Engine.*;
import java.util.*;
import java.util.regex.*;
import java.util.stream.Collectors;

/**
 * Advanced Dependency Resolution System for CLIQ Multi-Pass Compiler
 * 
 * This system provides comprehensive dependency analysis and resolution:
 * - Topological sorting of symbols based on dependencies
 * - Circular dependency detection and resolution
 * - Macro parameter dependency analysis
 * - Expression dependency extraction
 * - Lazy evaluation and memoization
 */
public class AdvancedDependencyResolver {
    
    // ==================== DEPENDENCY GRAPH ====================
    
    public static class DependencyGraph {
        private final Map<String, DependencyNode> nodes;
        private final Map<String, Set<String>> adjacencyList;
        private final Map<String, Set<String>> reverseAdjacencyList;
        
        public DependencyGraph() {
            this.nodes = new HashMap<>();
            this.adjacencyList = new HashMap<>();
            this.reverseAdjacencyList = new HashMap<>();
        }
        
        public void addNode(String name, DependencyNode node) {
            nodes.put(name, node);
            adjacencyList.putIfAbsent(name, new HashSet<>());
            reverseAdjacencyList.putIfAbsent(name, new HashSet<>());
        }
        
        public void addDependency(String from, String to) {
            adjacencyList.computeIfAbsent(from, k -> new HashSet<>()).add(to);
            reverseAdjacencyList.computeIfAbsent(to, k -> new HashSet<>()).add(from);
        }
        
        public DependencyNode getNode(String name) {
            return nodes.get(name);
        }
        
        public Set<String> getDependencies(String name) {
            return adjacencyList.getOrDefault(name, new HashSet<>());
        }
        
        public Set<String> getDependents(String name) {
            return reverseAdjacencyList.getOrDefault(name, new HashSet<>());
        }
        
        public Set<String> getAllNodes() {
            return new HashSet<>(nodes.keySet());
        }
        
        public boolean hasNode(String name) {
            return nodes.containsKey(name);
        }
        
        public void removeNode(String name) {
            nodes.remove(name);
            Set<String> deps = adjacencyList.remove(name);
            Set<String> dependents = reverseAdjacencyList.remove(name);
            
            if (deps != null) {
                for (String dep : deps) {
                    reverseAdjacencyList.computeIfAbsent(dep, k -> new HashSet<>()).remove(name);
                }
            }
            
            if (dependents != null) {
                for (String dependent : dependents) {
                    adjacencyList.computeIfAbsent(dependent, k -> new HashSet<>()).remove(name);
                }
            }
        }
    }
    
    // ==================== DEPENDENCY NODE ====================
    
    public static class DependencyNode {
        public enum Type {
            DEFINE, MATRIX, MACRO, VARIABLE, EXPRESSION, FUNCTION
        }
        
        public final String name;
        public final Type type;
        public final Object value;
        public final int lineNumber;
        public final Set<String> dependencies;
        public final Set<String> dependents;
        public boolean isResolved;
        public Object resolvedValue;
        public final Map<String, Object> metadata;
        
        public DependencyNode(String name, Type type, Object value, int lineNumber) {
            this.name = name;
            this.type = type;
            this.value = value;
            this.lineNumber = lineNumber;
            this.dependencies = new HashSet<>();
            this.dependents = new HashSet<>();
            this.isResolved = false;
            this.resolvedValue = null;
            this.metadata = new HashMap<>();
        }
        
        public void addDependency(String dependency) {
            dependencies.add(dependency);
        }
        
        public void addDependent(String dependent) {
            dependents.add(dependent);
        }
        
        public void setResolved(Object resolvedValue) {
            this.isResolved = true;
            this.resolvedValue = resolvedValue;
        }
        
        public void setMetadata(String key, Object value) {
            metadata.put(key, value);
        }
        
        public Object getMetadata(String key) {
            return metadata.get(key);
        }
        
        @Override
        public String toString() {
            return String.format("DependencyNode(name='%s', type=%s, resolved=%s, deps=%d)", 
                               name, type, isResolved, dependencies.size());
        }
    }
    
    // ==================== RESOLUTION RESULT ====================
    
    public static class ResolutionResult {
        public final List<String> resolutionOrder;
        public final List<String> circularDependencies;
        public final Map<String, Object> resolvedValues;
        public final Map<String, String> resolutionErrors;
        public final int totalResolved;
        public final int totalErrors;
        
        public ResolutionResult(List<String> resolutionOrder, 
                             List<String> circularDependencies,
                             Map<String, Object> resolvedValues,
                             Map<String, String> resolutionErrors) {
            this.resolutionOrder = new ArrayList<>(resolutionOrder);
            this.circularDependencies = new ArrayList<>(circularDependencies);
            this.resolvedValues = new HashMap<>(resolvedValues);
            this.resolutionErrors = new HashMap<>(resolutionErrors);
            this.totalResolved = resolvedValues.size();
            this.totalErrors = resolutionErrors.size();
        }
        
        public boolean hasErrors() {
            return !resolutionErrors.isEmpty() || !circularDependencies.isEmpty();
        }
        
        public boolean isFullyResolved() {
            return !hasErrors();
        }
        
        public List<String> getResolutionOrder() {
            return new ArrayList<>(resolutionOrder);
        }
        
        @Override
        public String toString() {
            return String.format("ResolutionResult(resolved=%d, errors=%d, circular=%d)", 
                               totalResolved, totalErrors, circularDependencies.size());
        }
    }
    
    // ==================== MAIN RESOLVER CLASS ====================
    
    private final DependencyGraph graph;
    private final Map<String, Object> evaluationCache;
    private final boolean verbose;
    private final boolean strictMode;
    
    public AdvancedDependencyResolver(boolean verbose, boolean strictMode) {
        this.graph = new DependencyGraph();
        this.evaluationCache = new HashMap<>();
        this.verbose = verbose;
        this.strictMode = strictMode;
    }
    
    public AdvancedDependencyResolver() {
        this(true, false);
    }
    
    // ==================== SYMBOL REGISTRATION ====================
    
    public void registerDefine(String name, String value, int lineNumber) {
        DependencyNode node = new DependencyNode(name, DependencyNode.Type.DEFINE, value, lineNumber);
        
        // Extract dependencies from the value
        Set<String> dependencies = extractDependencies(value);
        for (String dep : dependencies) {
            node.addDependency(dep);
        }
        
        graph.addNode(name, node);
        
        // Add edges to dependency graph
        for (String dep : dependencies) {
            graph.addDependency(name, dep);
        }
        
        if (verbose) {
            System.out.println("Registered DEFINE: " + name + " = " + value + " (deps: " + dependencies + ")");
        }
    }
    
    public void registerMatrix(String name, String matrixDefinition, int lineNumber) {
        DependencyNode node = new DependencyNode(name, DependencyNode.Type.MATRIX, matrixDefinition, lineNumber);
        
        // Extract dependencies from matrix definition
        Set<String> dependencies = extractDependencies(matrixDefinition);
        for (String dep : dependencies) {
            node.addDependency(dep);
        }
        
        graph.addNode(name, node);
        
        for (String dep : dependencies) {
            graph.addDependency(name, dep);
        }
        
        if (verbose) {
            System.out.println("Registered MATRIX: " + name + " (deps: " + dependencies + ")");
        }
    }
    
    public void registerMacro(String name, List<String> parameters, List<String> body, int lineNumber) {
        MacroDefinition macroDef = new MacroDefinition(name, parameters, body, lineNumber);
        DependencyNode node = new DependencyNode(name, DependencyNode.Type.MACRO, macroDef, lineNumber);
        
        // Extract dependencies from macro body
        Set<String> dependencies = new HashSet<>();
        for (String bodyLine : body) {
            dependencies.addAll(extractDependencies(bodyLine));
        }
        
        // Remove parameter names from dependencies (they're not external dependencies)
        for (String param : parameters) {
            dependencies.remove(param);
        }
        
        for (String dep : dependencies) {
            node.addDependency(dep);
        }
        
        graph.addNode(name, node);
        
        for (String dep : dependencies) {
            graph.addDependency(name, dep);
        }
        
        if (verbose) {
            System.out.println("Registered MACRO: " + name + " (params: " + parameters + ", deps: " + dependencies + ")");
        }
    }
    
    // ==================== DEPENDENCY EXTRACTION ====================
    
    private Set<String> extractDependencies(String expression) {
        Set<String> dependencies = new HashSet<>();
        
        // Extract identifiers that could be dependencies
        Pattern identPattern = Pattern.compile("\\b[a-zA-Z_][a-zA-Z0-9_]*\\b");
        Matcher matcher = identPattern.matcher(expression);
        
        while (matcher.find()) {
            String ident = matcher.group();
            
            // Filter out built-in functions and keywords
            if (!isBuiltInFunction(ident) && !isKeyword(ident)) {
                dependencies.add(ident);
            }
        }
        
        // Extract function call dependencies
        Pattern funcCallPattern = Pattern.compile("\\b([a-zA-Z_][a-zA-Z0-9_]*)\\s*\\(");
        Matcher funcMatcher = funcCallPattern.matcher(expression);
        
        while (funcMatcher.find()) {
            String funcName = funcMatcher.group(1);
            if (!isBuiltInFunction(funcName)) {
                dependencies.add(funcName);
            }
        }
        
        return dependencies;
    }
    
    private boolean isBuiltInFunction(String name) {
        Set<String> builtIns = Set.of("range", "sin", "cos", "tan", "sqrt", "abs", "log", "exp", 
                                     "floor", "ceil", "round", "pi", "e", "min", "max");
        return builtIns.contains(name.toLowerCase());
    }
    
    private boolean isKeyword(String name) {
        Set<String> keywords = Set.of("end", "if", "for", "while", "define", "matrix", "macro", 
                                      "measure", "true", "false", "null");
        return keywords.contains(name.toLowerCase());
    }
    
    // ==================== DEPENDENCY RESOLUTION ====================
    
    public ResolutionResult resolveDependencies() {
        if (verbose) {
            System.out.println("Resolving dependencies...");
        }
        
        // Detect circular dependencies
        List<String> circularDeps = detectCircularDependencies();
        
        // Perform topological sort
        List<String> resolutionOrder = topologicalSort();
        
        // Resolve symbols in order
        Map<String, Object> resolvedValues = new HashMap<>();
        Map<String, String> resolutionErrors = new HashMap<>();
        
        for (String symbolName : resolutionOrder) {
            try {
                Object value = resolveSymbol(symbolName);
                resolvedValues.put(symbolName, value);
                
                DependencyNode node = graph.getNode(symbolName);
                if (node != null) {
                    node.setResolved(value);
                }
                
                if (verbose) {
                    System.out.println("Resolved: " + symbolName + " = " + value);
                }
                
            } catch (Exception e) {
                String error = "Failed to resolve " + symbolName + ": " + e.getMessage();
                resolutionErrors.put(symbolName, error);
                
                if (verbose) {
                    System.err.println(error);
                }
                
                if (strictMode) {
                    break; // Stop on first error in strict mode
                }
            }
        }
        
        return new ResolutionResult(resolutionOrder, circularDeps, resolvedValues, resolutionErrors);
    }
    
    private Object resolveSymbol(String symbolName) throws Exception {
        // Check cache first
        if (evaluationCache.containsKey(symbolName)) {
            return evaluationCache.get(symbolName);
        }
        
        DependencyNode node = graph.getNode(symbolName);
        if (node == null) {
            throw new Exception("Symbol not found: " + symbolName);
        }
        
        // Resolve dependencies first
        for (String dep : node.dependencies) {
            if (!evaluationCache.containsKey(dep)) {
                resolveSymbol(dep); // Recursive resolution
            }
        }
        
        // Evaluate this symbol
        Object result = evaluateNode(node);
        
        // Cache the result
        evaluationCache.put(symbolName, result);
        
        return result;
    }
    
    private Object evaluateNode(DependencyNode node) throws Exception {
        switch (node.type) {
            case DEFINE:
                return evaluateDefine(node);
            case MATRIX:
                return evaluateMatrix(node);
            case MACRO:
                return evaluateMacro(node);
            default:
                return node.value; // Return as-is for other types
        }
    }
    
    private Object evaluateDefine(DependencyNode node) throws Exception {
        String expression = node.value.toString();
        
        // Substitute resolved dependencies
        for (String dep : node.dependencies) {
            Object depValue = evaluationCache.get(dep);
            if (depValue != null) {
                expression = expression.replaceAll("\\b" + Pattern.quote(dep) + "\\b", 
                                              Matcher.quoteReplacement(depValue.toString()));
            }
        }
        
        // Evaluate the expression
        return evaluateExpression(expression);
    }
    
    private Object evaluateMatrix(DependencyNode node) throws Exception {
        String matrixDef = node.value.toString();
        
        // For now, return the matrix definition as-is
        // In a full implementation, this would parse and create Matrix objects
        return matrixDef;
    }
    
    private Object evaluateMacro(DependencyNode node) throws Exception {
        MacroDefinition macroDef = (MacroDefinition) node.value;
        
        // For now, return the macro definition
        // In a full implementation, this would handle macro expansion
        return macroDef;
    }
    
    private Object evaluateExpression(String expression) throws Exception {
        // Simple expression evaluation
        expression = expression.trim();
        
        // Handle range expressions
        if (expression.startsWith("range(") && expression.endsWith(")")) {
            return evaluateRangeExpression(expression);
        }
        
        // Handle arithmetic expressions
        if (expression.matches(".*[+\\-*/].*")) {
            return evaluateArithmeticExpression(expression);
        }
        
        // Handle numeric literals
        if (expression.matches("-?\\d+(\\.\\d+)?")) {
            try {
                if (expression.contains(".")) {
                    return Double.parseDouble(expression);
                } else {
                    return Integer.parseInt(expression);
                }
            } catch (NumberFormatException e) {
                throw new Exception("Invalid number: " + expression);
            }
        }
        
        // Handle string literals
        if (expression.startsWith("\"") && expression.endsWith("\"")) {
            return expression.substring(1, expression.length() - 1);
        }
        
        // Return as string if nothing else matches
        return expression;
    }
    
    private Object evaluateRangeExpression(String rangeExpr) throws Exception {
        String content = rangeExpr.substring(6, rangeExpr.length() - 1); // Remove "range(" and ")"
        String[] parts = content.split(",");
        
        if (parts.length == 1) {
            int end = Integer.parseInt(parts[0].trim());
            List<Integer> result = new ArrayList<>();
            for (int i = 0; i < end; i++) {
                result.add(i);
            }
            return result.stream().map(String::valueOf).collect(Collectors.joining(","));
        } else if (parts.length == 2) {
            int start = Integer.parseInt(parts[0].trim());
            int end = Integer.parseInt(parts[1].trim());
            List<Integer> result = new ArrayList<>();
            for (int i = start; i < end; i++) {
                result.add(i);
            }
            return result.stream().map(String::valueOf).collect(Collectors.joining(","));
        } else {
            throw new Exception("Invalid range expression: " + rangeExpr);
        }
    }
    
    private Object evaluateArithmeticExpression(String expression) throws Exception {
        // Simple arithmetic evaluation
        try {
            // Handle addition
            if (expression.contains("+")) {
                String[] parts = expression.split("\\+", 2);
                double left = Double.parseDouble(evaluateExpression(parts[0].trim()).toString());
                double right = Double.parseDouble(evaluateExpression(parts[1].trim()).toString());
                return left + right;
            }
            
            // Handle subtraction
            if (expression.contains("-") && !expression.startsWith("-")) {
                int lastMinus = expression.lastIndexOf("-");
                String left = expression.substring(0, lastMinus);
                String right = expression.substring(lastMinus + 1);
                double leftVal = Double.parseDouble(evaluateExpression(left.trim()).toString());
                double rightVal = Double.parseDouble(evaluateExpression(right.trim()).toString());
                return leftVal - rightVal;
            }
            
            // Handle multiplication
            if (expression.contains("*")) {
                String[] parts = expression.split("\\*", 2);
                double left = Double.parseDouble(evaluateExpression(parts[0].trim()).toString());
                double right = Double.parseDouble(evaluateExpression(parts[1].trim()).toString());
                return left * right;
            }
            
            // Handle division
            if (expression.contains("/")) {
                String[] parts = expression.split("/", 2);
                double left = Double.parseDouble(evaluateExpression(parts[0].trim()).toString());
                double right = Double.parseDouble(evaluateExpression(parts[1].trim()).toString());
                if (right == 0) throw new Exception("Division by zero");
                return left / right;
            }
            
            return expression;
            
        } catch (Exception e) {
            throw new Exception("Failed to evaluate arithmetic expression: " + expression + " - " + e.getMessage());
        }
    }
    
    // ==================== CIRCULAR DEPENDENCY DETECTION ====================
    
    private List<String> detectCircularDependencies() {
        Set<String> visited = new HashSet<>();
        Set<String> recursionStack = new HashSet<>();
        List<String> circularDeps = new ArrayList<>();
        
        for (String node : graph.getAllNodes()) {
            if (!visited.contains(node)) {
                List<String> cycle = detectCircularDependencyUtil(node, visited, recursionStack, new ArrayList<>());
                if (!cycle.isEmpty()) {
                    circularDeps.addAll(cycle);
                }
            }
        }
        
        return circularDeps;
    }
    
    private List<String> detectCircularDependencyUtil(String node, Set<String> visited, 
                                                  Set<String> recursionStack, List<String> path) {
        visited.add(node);
        recursionStack.add(node);
        path.add(node);
        
        for (String neighbor : graph.getDependencies(node)) {
            if (!visited.contains(neighbor)) {
                List<String> cycle = detectCircularDependencyUtil(neighbor, visited, recursionStack, new ArrayList<>(path));
                if (!cycle.isEmpty()) {
                    return cycle;
                }
            } else if (recursionStack.contains(neighbor)) {
                // Found a cycle
                List<String> cycle = new ArrayList<>();
                int startIndex = path.indexOf(neighbor);
                for (int i = startIndex; i < path.size(); i++) {
                    cycle.add(path.get(i));
                }
                cycle.add(neighbor); // Complete the cycle
                return cycle;
            }
        }
        
        recursionStack.remove(node);
        return new ArrayList<>();
    }
    
    // ==================== TOPOLOGICAL SORT ====================
    
    private List<String> topologicalSort() {
        Set<String> visited = new HashSet<>();
        List<String> result = new ArrayList<>();
        Stack<String> stack = new Stack<>();
        
        for (String node : graph.getAllNodes()) {
            if (!visited.contains(node)) {
                topologicalSortUtil(node, visited, stack);
            }
        }
        
        while (!stack.isEmpty()) {
            result.add(stack.pop());
        }
        
        return result;
    }
    
    private void topologicalSortUtil(String node, Set<String> visited, Stack<String> stack) {
        visited.add(node);
        
        for (String neighbor : graph.getDependencies(node)) {
            if (!visited.contains(neighbor)) {
                topologicalSortUtil(neighbor, visited, stack);
            }
        }
        
        stack.push(node);
    }
    
    // ==================== UTILITY METHODS ====================
    
    public DependencyGraph getGraph() {
        return graph;
    }
    
    public Map<String, Object> getEvaluationCache() {
        return new HashMap<>(evaluationCache);
    }
    
    public void clearCache() {
        evaluationCache.clear();
    }
    
    public void printDependencyGraph() {
        System.out.println("\n=== DEPENDENCY GRAPH ===");
        for (String node : graph.getAllNodes()) {
            DependencyNode nodeInfo = graph.getNode(node);
            Set<String> deps = graph.getDependencies(node);
            System.out.println(node + " -> " + deps + " (resolved: " + nodeInfo.isResolved + ")");
        }
        System.out.println("========================\n");
    }
    
    public void printResolutionResult(ResolutionResult result) {
        System.out.println("\n=== DEPENDENCY RESOLUTION RESULT ===");
        System.out.println("Total resolved: " + result.totalResolved);
        System.out.println("Total errors: " + result.totalErrors);
        System.out.println("Circular dependencies: " + result.circularDependencies.size());
        
        if (!result.resolutionOrder.isEmpty()) {
            System.out.println("\nResolution order:");
            for (int i = 0; i < result.resolutionOrder.size(); i++) {
                String symbol = result.resolutionOrder.get(i);
                Object value = result.resolvedValues.get(symbol);
                System.out.println((i + 1) + ". " + symbol + " = " + value);
            }
        }
        
        if (!result.circularDependencies.isEmpty()) {
            System.out.println("\nCircular dependencies:");
            for (String cycle : result.circularDependencies) {
                System.out.println("  " + cycle);
            }
        }
        
        if (!result.resolutionErrors.isEmpty()) {
            System.out.println("\nResolution errors:");
            for (Map.Entry<String, String> entry : result.resolutionErrors.entrySet()) {
                System.out.println("  " + entry.getKey() + ": " + entry.getValue());
            }
        }
        
        System.out.println("===================================\n");
    }
    
    // ==================== MACRO DEFINITION CLASS ====================
    
    public static class MacroDefinition {
        public final String name;
        public final List<String> parameters;
        public final List<String> body;
        public final int lineNumber;
        
        public MacroDefinition(String name, List<String> parameters, List<String> body, int lineNumber) {
            this.name = name;
            this.parameters = new ArrayList<>(parameters);
            this.body = new ArrayList<>(body);
            this.lineNumber = lineNumber;
        }
        
        @Override
        public String toString() {
            return String.format("MacroDefinition(name='%s', params=%s, body_lines=%d)", 
                               name, parameters, body.size());
        }
    }
}