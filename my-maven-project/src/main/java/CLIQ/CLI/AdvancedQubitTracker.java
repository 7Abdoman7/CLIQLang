package CLIQ.CLI;

import Engine.*;
import java.util.*;
import java.util.regex.*;
import java.util.stream.Collectors;

/**
 * Advanced Qubit Tracker for CLIQ Multi-Pass Compiler
 * 
 * This system provides comprehensive qubit analysis and tracking:
 * - Dynamic qubit count calculation based on actual usage
 * - Qubit dependency analysis and optimization
 * - Qubit allocation and deallocation tracking
 * - Qubit alias and mapping resolution
 * - Qubit usage pattern analysis for optimization
 */
public class AdvancedQubitTracker {
    
    // ==================== QUBIT INFORMATION ====================
    
    public static class QubitInfo {
        public final int index;
        public final String name;
        public final Set<String> aliases;
        public final List<QubitOperation> operations;
        public final Map<String, Object> properties;
        public boolean isActive;
        public int firstUsedAt;
        public int lastUsedAt;
        
        public QubitInfo(int index, String name) {
            this.index = index;
            this.name = name != null ? name : "q" + index;
            this.aliases = new HashSet<>();
            this.operations = new ArrayList<>();
            this.properties = new HashMap<>();
            this.isActive = false;
            this.firstUsedAt = -1;
            this.lastUsedAt = -1;
        }
        
        public void addAlias(String alias) {
            if (alias != null && !alias.isEmpty()) {
                aliases.add(alias);
            }
        }
        
        public void addOperation(QubitOperation op) {
            operations.add(op);
            if (firstUsedAt == -1) {
                firstUsedAt = op.lineNumber;
            }
            lastUsedAt = op.lineNumber;
            isActive = true;
        }
        
        public void setProperty(String key, Object value) {
            properties.put(key, value);
        }
        
        public Object getProperty(String key) {
            return properties.get(key);
        }
        
        public boolean hasAlias(String alias) {
            return aliases.contains(alias);
        }
        
        public int getOperationCount() {
            return operations.size();
        }
        
        public boolean isUsed() {
            return !operations.isEmpty();
        }
        
        @Override
        public String toString() {
            return String.format("QubitInfo(index=%d, name='%s', aliases=%s, operations=%d, active=%s)", 
                               index, name, aliases, operations.size(), isActive);
        }
    }
    
    // ==================== QUBIT OPERATION ====================
    
    public static class QubitOperation {
        public enum Type {
            GATE, MEASUREMENT, RESET, CONTROL, TARGET,
            INITIALIZATION, DEALLOCATION, ALIAS
        }
        
        public final Type type;
        public final String gateName;
        public final Set<Integer> involvedQubits;
        public final int lineNumber;
        public final Map<String, Object> metadata;
        
        public QubitOperation(Type type, String gateName, Set<Integer> qubits, int lineNumber) {
            this.type = type;
            this.gateName = gateName;
            this.involvedQubits = new HashSet<>(qubits);
            this.lineNumber = lineNumber;
            this.metadata = new HashMap<>();
        }
        
        public boolean involvesQubit(int qubitIndex) {
            return involvedQubits.contains(qubitIndex);
        }
        
        public void addMetadata(String key, Object value) {
            metadata.put(key, value);
        }
        
        @Override
        public String toString() {
            return String.format("QubitOp(%s: %s, qubits=%s, line=%d)", 
                               type, gateName, involvedQubits, lineNumber);
        }
    }
    
    // ==================== QUBIT ANALYSIS RESULT ====================
    
    public static class QubitAnalysisResult {
        public final int totalQubits;
        public final int activeQubits;
        public final int maxConcurrentQubits;
        public final Map<Integer, QubitInfo> qubitMap;
        public final List<QubitOperation> operations;
        public final Map<String, Object> statistics;
        public final List<String> recommendations;
        
        public QubitAnalysisResult(Map<Integer, QubitInfo> qubitMap, 
                                 List<QubitOperation> operations) {
            this.qubitMap = new HashMap<>(qubitMap);
            this.operations = new ArrayList<>(operations);
            
            this.totalQubits = qubitMap.size();
            this.activeQubits = (int) qubitMap.values().stream().filter(QubitInfo::isUsed).count();
            this.maxConcurrentQubits = calculateMaxConcurrentQubits();
            this.statistics = calculateStatistics();
            this.recommendations = generateRecommendations();
        }
        
        private int calculateMaxConcurrentQubits() {
            // Track qubit usage over time to find peak concurrent usage
            Map<Integer, Integer> qubitLifetimes = new HashMap<>();
            
            for (QubitInfo qubit : qubitMap.values()) {
                if (qubit.isUsed()) {
                    qubitLifetimes.put(qubit.index, qubit.lastUsedAt - qubit.firstUsedAt + 1);
                }
            }
            
            // Simplified calculation - in practice, this would analyze operation overlap
            return activeQubits;
        }
        
        private Map<String, Object> calculateStatistics() {
            Map<String, Object> stats = new HashMap<>();
            
            stats.put("total_operations", operations.size());
            stats.put("avg_operations_per_qubit", operations.size() / (double) Math.max(1, activeQubits));
            stats.put("qubit_utilization", activeQubits / (double) Math.max(1, totalQubits));
            
            // Operation type distribution
            Map<QubitOperation.Type, Long> typeDistribution = operations.stream()
                .collect(Collectors.groupingBy(op -> op.type, Collectors.counting()));
            stats.put("operation_distribution", typeDistribution);
            
            // Qubit with most operations
            Optional<QubitInfo> busiestQubit = qubitMap.values().stream()
                .max(Comparator.comparingInt(QubitInfo::getOperationCount));
            busiestQubit.ifPresent(q -> stats.put("busiest_qubit", q.index));
            
            return stats;
        }
        
        private List<String> generateRecommendations() {
            List<String> recommendations = new ArrayList<>();
            
            double utilization = (Double) statistics.get("qubit_utilization");
            if (utilization < 0.5) {
                recommendations.add("Low qubit utilization (" + String.format("%.1f%%", utilization * 100) + 
                                 "). Consider reducing qubit count or optimizing qubit reuse.");
            }
            
            if (maxConcurrentQubits < activeQubits) {
                recommendations.add("Qubit reuse opportunity detected. Maximum concurrent qubits (" + 
                                 maxConcurrentQubits + ") is less than total active qubits (" + 
                                 activeQubits + ").");
            }
            
            // Check for unused qubits
            long unusedQubits = qubitMap.values().stream()
                .filter(q -> !q.isUsed()).count();
            if (unusedQubits > 0) {
                recommendations.add(unusedQubits + " qubits are never used and can be removed.");
            }
            
            return recommendations;
        }
        
        public int getOptimalQubitCount() {
            // Return the minimum qubit count needed
            return Math.max(activeQubits, maxConcurrentQubits);
        }
        
        public List<Integer> getUsedQubitIndices() {
            return qubitMap.values().stream()
                .filter(QubitInfo::isUsed)
                .map(q -> q.index)
                .sorted()
                .collect(Collectors.toList());
        }
        
        public List<Integer> getUnusedQubitIndices() {
            return qubitMap.values().stream()
                .filter(q -> !q.isUsed())
                .map(q -> q.index)
                .sorted()
                .collect(Collectors.toList());
        }
    }
    
    // ==================== MAIN TRACKER CLASS ====================
    
    private final Map<Integer, QubitInfo> qubits;
    private final List<QubitOperation> operations;
    private final Map<String, Integer> nameToIndex;
    private final boolean verbose;
    
    public AdvancedQubitTracker(boolean verbose) {
        this.qubits = new HashMap<>();
        this.operations = new ArrayList<>();
        this.nameToIndex = new HashMap<>();
        this.verbose = verbose;
    }
    
    public AdvancedQubitTracker() {
        this(false);
    }
    
    // ==================== QUBIT MANAGEMENT ====================
    
    public void registerQubit(int index, String name) {
        if (!qubits.containsKey(index)) {
            QubitInfo info = new QubitInfo(index, name);
            qubits.put(index, info);
            if (name != null && !name.isEmpty()) {
                nameToIndex.put(name, index);
            }
            
            if (verbose) {
                System.out.println("Registered qubit " + index + " with name '" + name + "'");
            }
        }
    }
    
    public void addQubitAlias(int index, String alias) {
        QubitInfo info = qubits.get(index);
        if (info != null) {
            info.addAlias(alias);
            nameToIndex.put(alias, index);
            
            if (verbose) {
                System.out.println("Added alias '" + alias + "' for qubit " + index);
            }
        }
    }
    
    public void recordOperation(String gateName, List<String> qubitExpressions, int lineNumber) {
        Set<Integer> resolvedQubits = resolveQubitExpressions(qubitExpressions, lineNumber);
        
        if (!resolvedQubits.isEmpty()) {
            QubitOperation.Type type = determineOperationType(gateName);
            QubitOperation op = new QubitOperation(type, gateName, resolvedQubits, lineNumber);
            
            operations.add(op);
            
            // Update qubit information
            for (int qubitIndex : resolvedQubits) {
                QubitInfo info = ensureQubitExists(qubitIndex);
                info.addOperation(op);
            }
            
            if (verbose) {
                System.out.println("Recorded operation: " + gateName + " on qubits " + resolvedQubits + 
                                 " at line " + lineNumber);
            }
        }
    }
    
    public void recordMeasurement(List<String> qubitExpressions, int lineNumber) {
        Set<Integer> resolvedQubits = resolveQubitExpressions(qubitExpressions, lineNumber);
        
        for (int qubitIndex : resolvedQubits) {
            QubitOperation op = new QubitOperation(QubitOperation.Type.MEASUREMENT, 
                                                 "MEASURE", Set.of(qubitIndex), lineNumber);
            operations.add(op);
            
            QubitInfo info = ensureQubitExists(qubitIndex);
            info.addOperation(op);
            info.setProperty("measured", true);
        }
        
        if (verbose) {
            System.out.println("Recorded measurement on qubits " + resolvedQubits + " at line " + lineNumber);
        }
    }
    
    // ==================== QUBIT RESOLUTION ====================
    
    private Set<Integer> resolveQubitExpressions(List<String> expressions, int lineNumber) {
        Set<Integer> resolved = new HashSet<>();
        
        for (String expr : expressions) {
            Set<Integer> exprQubits = resolveQubitExpression(expr, lineNumber);
            resolved.addAll(exprQubits);
        }
        
        return resolved;
    }
    
    private Set<Integer> resolveQubitExpression(String expression, int lineNumber) {
        Set<Integer> qubits = new HashSet<>();
        
        // Handle direct qubit indices: [0], [1,2,3]
        Pattern indexPattern = Pattern.compile("\\[(\\d+(?:,\\d+)*)\\]");
        Matcher indexMatcher = indexPattern.matcher(expression);
        
        while (indexMatcher.find()) {
            String indicesStr = indexMatcher.group(1);
            String[] indices = indicesStr.split(",");
            for (String indexStr : indices) {
                try {
                    int index = Integer.parseInt(indexStr.trim());
                    qubits.add(index);
                } catch (NumberFormatException e) {
                    if (verbose) {
                        System.err.println("Invalid qubit index '" + indexStr + "' at line " + lineNumber);
                    }
                }
            }
        }
        
        // Handle range expressions: [range(3)], [range(1,4)]
        Pattern rangePattern = Pattern.compile("\\[range\\(([^)]+)\\)\\]");
        Matcher rangeMatcher = rangePattern.matcher(expression);
        
        while (rangeMatcher.find()) {
            String rangeContent = rangeMatcher.group(1);
            Set<Integer> rangeQubits = resolveRangeExpression(rangeContent, lineNumber);
            qubits.addAll(rangeQubits);
        }
        
        // Handle variable references: [QUBITS], [my_qubits]
        Pattern varPattern = Pattern.compile("\\[([a-zA-Z_][a-zA-Z0-9_]*)\\]");
        Matcher varMatcher = varPattern.matcher(expression);
        
        while (varMatcher.find()) {
            String varName = varMatcher.group(1);
            Set<Integer> varQubits = resolveVariableReference(varName, lineNumber);
            qubits.addAll(varQubits);
        }
        
        // Handle arithmetic expressions: [i+1], [end-1]
        Pattern arithPattern = Pattern.compile("\\[([^\\[\\]]+[+\\-*/][^\\[\\]]+)\\]");
        Matcher arithMatcher = arithPattern.matcher(expression);
        
        while (arithMatcher.find()) {
            String arithExpr = arithMatcher.group(1);
            Set<Integer> arithQubits = resolveArithmeticExpression(arithExpr, lineNumber);
            qubits.addAll(arithQubits);
        }
        
        return qubits;
    }
    
    private Set<Integer> resolveRangeExpression(String rangeContent, int lineNumber) {
        Set<Integer> qubits = new HashSet<>();
        
        try {
            String[] parts = rangeContent.split(",");
            if (parts.length == 1) {
                int end = Integer.parseInt(parts[0].trim());
                for (int i = 0; i < end; i++) {
                    qubits.add(i);
                }
            } else if (parts.length == 2) {
                int start = Integer.parseInt(parts[0].trim());
                int end = Integer.parseInt(parts[1].trim());
                for (int i = start; i < end; i++) {
                    qubits.add(i);
                }
            } else if (parts.length == 3) {
                int start = Integer.parseInt(parts[0].trim());
                int end = Integer.parseInt(parts[1].trim());
                int step = Integer.parseInt(parts[2].trim());
                for (int i = start; i < end; i += step) {
                    qubits.add(i);
                }
            }
        } catch (NumberFormatException e) {
            if (verbose) {
                System.err.println("Invalid range expression '" + rangeContent + "' at line " + lineNumber);
            }
        }
        
        return qubits;
    }
    
    private Set<Integer> resolveVariableReference(String varName, int lineNumber) {
        Set<Integer> qubits = new HashSet<>();
        
        // Check if it's a known qubit name/alias
        Integer qubitIndex = nameToIndex.get(varName);
        if (qubitIndex != null) {
            qubits.add(qubitIndex);
            return qubits;
        }
        
        // For now, we can't resolve arbitrary variables without the full context
        // In a complete implementation, this would interface with the symbol table
        if (verbose) {
            System.out.println("Cannot resolve variable reference '" + varName + "' at line " + lineNumber);
        }
        
        return qubits;
    }
    
    private Set<Integer> resolveArithmeticExpression(String expression, int lineNumber) {
        Set<Integer> qubits = new HashSet<>();
        
        try {
            // Simple arithmetic evaluation
            expression = expression.trim();
            
            // Handle "end-1" pattern
            if (expression.equals("end-1")) {
                // Find the maximum qubit index used so far
                int maxIndex = qubits.stream().mapToInt(Integer::intValue).max().orElse(0);
                qubits.add(Math.max(0, maxIndex - 1));
                return qubits;
            }
            
            // Handle "i+1" type expressions (simplified)
            Pattern varPlusNumberPattern = Pattern.compile("([a-zA-Z_][a-zA-Z0-9_]*)\\s*([+\\-])\\s*(\\d+)");
            Matcher matcher = varPlusNumberPattern.matcher(expression);
            
            if (matcher.matches()) {
                String varName = matcher.group(1);
                String operator = matcher.group(2);
                int number = Integer.parseInt(matcher.group(3));
                
                Integer baseIndex = nameToIndex.get(varName);
                if (baseIndex != null) {
                    int result = operator.equals("+") ? baseIndex + number : baseIndex - number;
                    if (result >= 0) {
                        qubits.add(result);
                    }
                }
            }
            
        } catch (Exception e) {
            if (verbose) {
                System.err.println("Failed to resolve arithmetic expression '" + expression + 
                                 "' at line " + lineNumber + ": " + e.getMessage());
            }
        }
        
        return qubits;
    }
    
    private QubitOperation.Type determineOperationType(String gateName) {
        if (gateName.equalsIgnoreCase("MEASURE") || gateName.equalsIgnoreCase("MEAS")) {
            return QubitOperation.Type.MEASUREMENT;
        } else if (gateName.equalsIgnoreCase("RESET")) {
            return QubitOperation.Type.RESET;
        } else if (gateName.toLowerCase().contains("control") || gateName.toLowerCase().contains("cnot")) {
            return QubitOperation.Type.CONTROL;
        } else {
            return QubitOperation.Type.GATE;
        }
    }
    
    private QubitInfo ensureQubitExists(int index) {
        if (!qubits.containsKey(index)) {
            registerQubit(index, null);
        }
        return qubits.get(index);
    }
    
    // ==================== ANALYSIS METHODS ====================
    
    public QubitAnalysisResult analyze() {
        if (verbose) {
            System.out.println("Analyzing qubit usage...");
            System.out.println("Total qubits registered: " + qubits.size());
            System.out.println("Total operations recorded: " + operations.size());
        }
        
        return new QubitAnalysisResult(qubits, operations);
    }
    
    public int getMinimumQubitCount() {
        QubitAnalysisResult result = analyze();
        return result.getOptimalQubitCount();
    }
    
    public List<Integer> getUsedQubitIndices() {
        return qubits.values().stream()
            .filter(QubitInfo::isUsed)
            .map(q -> q.index)
            .sorted()
            .collect(Collectors.toList());
    }
    
    public List<Integer> getUnusedQubitIndices() {
        return qubits.values().stream()
            .filter(q -> !q.isUsed())
            .map(q -> q.index)
            .sorted()
            .collect(Collectors.toList());
    }
    
    public QubitInfo getQubitInfo(int index) {
        return qubits.get(index);
    }
    
    public QubitInfo getQubitInfo(String name) {
        Integer index = nameToIndex.get(name);
        return index != null ? qubits.get(index) : null;
    }
    
    public Map<Integer, QubitInfo> getAllQubits() {
        return new HashMap<>(qubits);
    }
    
    public List<QubitOperation> getOperations() {
        return new ArrayList<>(operations);
    }
    
    // ==================== OPTIMIZATION SUGGESTIONS ====================
    
    public List<String> getOptimizationSuggestions() {
        QubitAnalysisResult result = analyze();
        return result.recommendations;
    }
    
    public Map<Integer, Integer> suggestQubitRemapping() {
        // Suggest a more compact qubit mapping
        Map<Integer, Integer> remapping = new HashMap<>();
        List<Integer> usedQubits = getUsedQubitIndices();
        
        for (int i = 0; i < usedQubits.size(); i++) {
            remapping.put(usedQubits.get(i), i);
        }
        
        return remapping;
    }
    
    // ==================== UTILITY METHODS ====================
    
    public void printSummary() {
        QubitAnalysisResult result = analyze();
        
        System.out.println("\n=== QUBIT ANALYSIS SUMMARY ===");
        System.out.println("Total qubits: " + result.totalQubits);
        System.out.println("Active qubits: " + result.activeQubits);
        System.out.println("Optimal qubit count: " + result.getOptimalQubitCount());
        System.out.println("Total operations: " + result.operations.size());
        
        System.out.println("\nUsed qubits: " + result.getUsedQubitIndices());
        System.out.println("Unused qubits: " + result.getUnusedQubitIndices());
        
        System.out.println("\nStatistics:");
        for (Map.Entry<String, Object> entry : result.statistics.entrySet()) {
            System.out.println("  " + entry.getKey() + ": " + entry.getValue());
        }
        
        if (!result.recommendations.isEmpty()) {
            System.out.println("\nOptimization Recommendations:");
            for (String rec : result.recommendations) {
                System.out.println("  - " + rec);
            }
        }
        
        System.out.println("===============================\n");
    }
    
    public void reset() {
        qubits.clear();
        operations.clear();
        nameToIndex.clear();
    }
}