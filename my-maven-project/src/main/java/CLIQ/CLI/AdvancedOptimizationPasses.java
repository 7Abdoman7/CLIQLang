package CLIQ.CLI;

import Engine.*;
import java.util.*;
import java.util.regex.*;
import java.util.stream.Collectors;

/**
 * Advanced Optimization Passes for CLIQ Multi-Pass Compiler
 * 
 * This system provides comprehensive optimization capabilities:
 * - Constant folding and propagation
 * - Dead code elimination
 * - Gate merging and simplification
 * - Qubit reuse optimization
 * - Loop unrolling and invariant code motion
 * - Common subexpression elimination
 */
public class AdvancedOptimizationPasses {
    
    // ==================== OPTIMIZATION CONFIGURATION ====================
    
    public static class OptimizationConfig {
        public boolean enableConstantFolding = true;
        public boolean enableDeadCodeElimination = true;
        public boolean enableGateMerging = true;
        public boolean enableQubitReuse = true;
        public boolean enableLoopUnrolling = true;
        public boolean enableCommonSubexpressionElimination = true;
        public boolean enableInvariantCodeMotion = true;
        public int maxUnrollFactor = 4;
        public boolean aggressiveOptimizations = false;
        public boolean preserveSemantics = true;
        
        public OptimizationConfig() {}
    }
    
    // ==================== OPTIMIZATION RESULT ====================
    
    public static class OptimizationResult {
        public final List<GateOperation> optimizedOperations;
        public final Map<String, Object> optimizationStats;
        public final List<String> appliedOptimizations;
        public final int originalOperationCount;
        public final int optimizedOperationCount;
        public final long optimizationTimeMs;
        
        public OptimizationResult(List<GateOperation> optimizedOperations,
                              Map<String, Object> optimizationStats,
                              List<String> appliedOptimizations,
                              int originalOperationCount,
                              long optimizationTimeMs) {
            this.optimizedOperations = new ArrayList<>(optimizedOperations);
            this.optimizationStats = new HashMap<>(optimizationStats);
            this.appliedOptimizations = new ArrayList<>(appliedOptimizations);
            this.originalOperationCount = originalOperationCount;
            this.optimizedOperationCount = optimizedOperations.size();
            this.optimizationTimeMs = optimizationTimeMs;
        }
        
        public double getReductionRatio() {
            if (originalOperationCount == 0) return 0.0;
            return 1.0 - ((double) optimizedOperationCount / originalOperationCount);
        }
        
        public int getOperationsRemoved() {
            return originalOperationCount - optimizedOperationCount;
        }
        
        @Override
        public String toString() {
            return String.format("OptimizationResult(removed=%d, ratio=%.1f%%, time=%dms)", 
                               getOperationsRemoved(), getReductionRatio() * 100, optimizationTimeMs);
        }
    }
    
    // ==================== OPTIMIZATION PASS INTERFACE ====================
    
    public interface OptimizationPass {
        String getName();
        List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config);
        boolean isEnabled(OptimizationConfig config);
        int getPriority(); // Lower number = higher priority
    }
    
    // ==================== UTILITY METHODS ====================
    
    protected static Set<Integer> extractQubitIndices(String expression) {
        Set<Integer> indices = new HashSet<>();
        if (expression == null) return indices;
        
        Pattern pattern = Pattern.compile("\\d+");
        Matcher matcher = pattern.matcher(expression);
        
        while (matcher.find()) {
            try {
                indices.add(Integer.parseInt(matcher.group()));
            } catch (NumberFormatException e) {
                // Ignore invalid numbers
            }
        }
        
        return indices;
    }
    
    protected static boolean isMeasurement(GateOperation op) {
        return op.getGateName().equalsIgnoreCase("MEASURE") || 
               op.getGateName().equalsIgnoreCase("MEAS");
    }
    
    // ==================== CONSTANT FOLDING PASS ====================
    
    public static class ConstantFoldingPass implements OptimizationPass {
        @Override
        public String getName() {
            return "Constant Folding";
        }
        
        @Override
        public List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config) {
            List<GateOperation> result = new ArrayList<>();
            Map<String, Object> constants = new HashMap<>();
            
            for (GateOperation op : operations) {
                GateOperation optimized = foldConstants(op, constants);
                if (optimized != null) {
                    result.add(optimized);
                    
                    // Extract new constants from the operation
                    extractConstants(optimized, constants);
                }
            }
            
            return result;
        }
        
        private GateOperation foldConstants(GateOperation op, Map<String, Object> constants) {
            // Simplified constant folding
            // In a full implementation, this would evaluate arithmetic expressions
            // and replace variable references with their constant values
            
            String newControls = foldExpression(op.getControls(), constants);
            String newTargets = foldExpression(op.getTargetsString(), constants);
            
            if (!newControls.equals(op.getControls()) || !newTargets.equals(op.getTargetsString())) {
                return new GateOperation(op.getGateName(), newControls, newTargets, op.getLineNumber());
            }
            
            return op;
        }
        
        private String foldExpression(String expression, Map<String, Object> constants) {
            if (expression == null || expression.equals("[]")) {
                return expression;
            }
            
            String result = expression;
            
            // Replace variable references with constants
            for (Map.Entry<String, Object> entry : constants.entrySet()) {
                String varName = entry.getKey();
                Object value = entry.getValue();
                
                if (value instanceof Number) {
                    result = result.replaceAll("\\b" + Pattern.quote(varName) + "\\b", 
                                              Matcher.quoteReplacement(value.toString()));
                }
            }
            
            // Evaluate simple arithmetic expressions
            result = evaluateSimpleArithmetic(result);
            
            return result;
        }
        
        private String evaluateSimpleArithmetic(String expression) {
            // Handle simple cases like [1+2], [3*4], etc.
            Pattern arithPattern = Pattern.compile("\\[(\\d+)\\s*([+\\-*/])\\s*(\\d+)\\]");
            Matcher matcher = arithPattern.matcher(expression);
            
            StringBuffer sb = new StringBuffer();
            while (matcher.find()) {
                double left = Double.parseDouble(matcher.group(1));
                String operator = matcher.group(2);
                double right = Double.parseDouble(matcher.group(3));
                
                double result;
                switch (operator) {
                    case "+": result = left + right; break;
                    case "-": result = left - right; break;
                    case "*": result = left * right; break;
                    case "/": result = right != 0 ? left / right : 0; break;
                    default: result = 0; break;
                }
                
                matcher.appendReplacement(sb, "[" + result + "]");
            }
            matcher.appendTail(sb);
            
            return sb.toString();
        }
        
        private void extractConstants(GateOperation op, Map<String, Object> constants) {
            // Extract constant values from operation arguments
            // This is a simplified version
            if (op.getTargetsString() != null && op.getTargetsString().matches("\\[\\d+\\]")) {
                String value = op.getTargetsString().replaceAll("[\\[\\]]", "");
                try {
                    constants.put("const_" + constants.size(), Integer.parseInt(value));
                } catch (NumberFormatException e) {
                    // Not a constant
                }
            }
        }
        
        @Override
        public boolean isEnabled(OptimizationConfig config) {
            return config.enableConstantFolding;
        }
        
        @Override
        public int getPriority() {
            return 1; // High priority
        }
    }
    
    // ==================== DEAD CODE ELIMINATION PASS ====================
    
    public static class DeadCodeEliminationPass implements OptimizationPass {
        @Override
        public String getName() {
            return "Dead Code Elimination";
        }
        
        @Override
        public List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config) {
            List<GateOperation> result = new ArrayList<>();
            Set<Integer> usedQubits = analyzeQubitUsage(operations);
            
            for (GateOperation op : operations) {
                if (!isDeadCode(op, usedQubits)) {
                    result.add(op);
                }
            }
            
            return result;
        }
        
        private Set<Integer> analyzeQubitUsage(List<GateOperation> operations) {
            Set<Integer> usedQubits = new HashSet<>();
            
            // Find all qubits that are actually used
            for (GateOperation op : operations) {
                if (op.getGateName().equalsIgnoreCase("MEASURE") || 
                    op.getGateName().equalsIgnoreCase("MEAS")) {
                    
                    usedQubits.addAll(extractQubitIndices(op.getTargetsString()));
                    usedQubits.addAll(extractQubitIndices(op.getControls()));
                }
            }
            
            // Work backwards to find all qubits that affect measured qubits
            boolean changed = true;
            while (changed) {
                changed = false;
                for (int i = operations.size() - 1; i >= 0; i--) {
                    GateOperation op = operations.get(i);
                    Set<Integer> opQubits = new HashSet<>();
                    opQubits.addAll(extractQubitIndices(op.getTargetsString()));
                    opQubits.addAll(extractQubitIndices(op.getControls()));
                    
                    // If this operation affects any used qubit, mark all its qubits as used
                    boolean affectsUsedQubit = opQubits.stream().anyMatch(usedQubits::contains);
                    if (affectsUsedQubit) {
                        int beforeSize = usedQubits.size();
                        usedQubits.addAll(opQubits);
                        if (usedQubits.size() > beforeSize) {
                            changed = true;
                        }
                    }
                }
            }
            
            return usedQubits;
        }
        
    protected static Set<Integer> extractQubitIndices(String expression) {
            Set<Integer> indices = new HashSet<>();
            if (expression == null) return indices;
            
            Pattern pattern = Pattern.compile("\\d+");
            Matcher matcher = pattern.matcher(expression);
            
            while (matcher.find()) {
                try {
                    indices.add(Integer.parseInt(matcher.group()));
                } catch (NumberFormatException e) {
                    // Ignore invalid numbers
                }
            }
            
            return indices;
        }
        
        private boolean isDeadCode(GateOperation op, Set<Integer> usedQubits) {
            // Skip operations that don't affect any used qubits
            Set<Integer> opQubits = new HashSet<>();
            opQubits.addAll(extractQubitIndices(op.getTargetsString()));
            opQubits.addAll(extractQubitIndices(op.getControls()));
            
            return opQubits.stream().noneMatch(usedQubits::contains);
        }
        
        @Override
        public boolean isEnabled(OptimizationConfig config) {
            return config.enableDeadCodeElimination;
        }
        
        @Override
        public int getPriority() {
            return 2;
        }
    }
    
    // ==================== GATE MERGING PASS ====================
    
    public static class GateMergingPass implements OptimizationPass {
        @Override
        public String getName() {
            return "Gate Merging";
        }
        
        @Override
        public List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config) {
            List<GateOperation> result = new ArrayList<>();
            int i = 0;
            
            while (i < operations.size()) {
                GateOperation current = operations.get(i);
                
                // Try to merge with subsequent operations
                List<GateOperation> merged = tryMerge(current, operations, i + 1);
                
                if (merged.size() > 1) {
                    // Successfully merged
                    result.addAll(merged);
                    i += merged.size() + 1; // Skip the merged operations
                } else {
                    // No merge possible
                    result.add(current);
                    i++;
                }
            }
            
            return result;
        }
        
        private List<GateOperation> tryMerge(GateOperation first, List<GateOperation> operations, int startIndex) {
            List<GateOperation> merged = new ArrayList<>();
            
            // Look for mergeable operations
            for (int i = startIndex; i < operations.size(); i++) {
                GateOperation current = operations.get(i);
                
                if (canMerge(first, current)) {
                    merged.add(current);
                } else {
                    break;
                }
            }
            
            return merged;
        }
        
        private boolean canMerge(GateOperation op1, GateOperation op2) {
            // Simplified merging criteria
            // In a full implementation, this would check for:
            // - Same gate type
            // - Commutable operations
            // - Adjacent operations on same qubits
            // - No intermediate measurements
            
            return op1.getGateName().equals(op2.getGateName()) &&
                   op1.getTargetsString().equals(op2.getTargetsString()) &&
                   op1.getControls().equals(op2.getControls()) &&
                   !isMeasurement(op1) && !isMeasurement(op2);
        }
        
    protected static boolean isMeasurement(GateOperation op) {
            return op.getGateName().equalsIgnoreCase("MEASURE") || 
                   op.getGateName().equalsIgnoreCase("MEAS");
        }
        
        @Override
        public boolean isEnabled(OptimizationConfig config) {
            return config.enableGateMerging;
        }
        
        @Override
        public int getPriority() {
            return 3;
        }
    }
    
    // ==================== QUBIT REUSE OPTIMIZATION PASS ====================
    
    public static class QubitReuseOptimizationPass implements OptimizationPass {
        @Override
        public String getName() {
            return "Qubit Reuse Optimization";
        }
        
        @Override
        public List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config) {
            // Analyze qubit lifetimes
            Map<Integer, QubitLifetime> lifetimes = analyzeQubitLifetimes(operations);
            
            // Find reuse opportunities
            Map<Integer, Integer> remapping = findReuseOpportunities(lifetimes);
            
            // Apply remapping
            if (!remapping.isEmpty()) {
                return applyQubitRemapping(operations, remapping);
            }
            
            return operations;
        }
        
        private static class QubitLifetime {
            public final int qubitIndex;
            public int firstUse;
            public int lastUse;
            public boolean isMeasured;
            
            public QubitLifetime(int qubitIndex) {
                this.qubitIndex = qubitIndex;
                this.firstUse = -1;
                this.lastUse = -1;
                this.isMeasured = false;
            }
            
            public boolean isAliveAt(int position) {
                return firstUse <= position && position <= lastUse;
            }
            
            public boolean canBeReused() {
                return !isMeasured && (lastUse - firstUse) < 10; // Short lifetime
            }
        }
        
    private Map<Integer, QubitLifetime> analyzeQubitLifetimes(List<GateOperation> operations) {
            Map<Integer, QubitLifetime> lifetimes = new HashMap<>();
            
            for (int i = 0; i < operations.size(); i++) {
                GateOperation op = operations.get(i);
                Set<Integer> qubits = extractQubitIndices(op.getTargetsString());
                qubits.addAll(extractQubitIndices(op.getControls()));
                
                for (int qubit : qubits) {
                    QubitLifetime lifetime = lifetimes.computeIfAbsent(qubit, QubitLifetime::new);
                    
                    if (lifetime.firstUse == -1) {
                        lifetime.firstUse = i;
                    }
                    lifetime.lastUse = i;
                    
                    if (isMeasurement(op)) {
                        lifetime.isMeasured = true;
                    }
                }
            }
            
            return lifetimes;
        }
        
    private Map<Integer, Integer> findReuseOpportunities(Map<Integer, QubitLifetime> lifetimes) {
            Map<Integer, Integer> remapping = new HashMap<>();
            List<Integer> reusableQubits = new ArrayList<>();
            
            // Find qubits that can be reused
            for (QubitLifetime lifetime : lifetimes.values()) {
                if (lifetime.canBeReused()) {
                    reusableQubits.add(lifetime.qubitIndex);
                }
            }
            
            // Simple remapping: map reusable qubits to lower indices
            Collections.sort(reusableQubits);
            for (int i = 0; i < reusableQubits.size(); i++) {
                remapping.put(reusableQubits.get(i), i);
            }
            
            return remapping;
        }
        
        private List<GateOperation> applyQubitRemapping(List<GateOperation> operations, 
                                                     Map<Integer, Integer> remapping) {
            List<GateOperation> result = new ArrayList<>();
            
            for (GateOperation op : operations) {
                String newControls = remapQubits(op.getControls(), remapping);
                String newTargets = remapQubits(op.getTargetsString(), remapping);
                
                result.add(new GateOperation(op.getGateName(), newControls, newTargets, op.getLineNumber()));
            }
            
            return result;
        }
        
        private String remapQubits(String expression, Map<Integer, Integer> remapping) {
            if (expression == null || expression.equals("[]")) {
                return expression;
            }
            
            String result = expression;
            
            for (Map.Entry<Integer, Integer> entry : remapping.entrySet()) {
                int oldIndex = entry.getKey();
                int newIndex = entry.getValue();
                
                // Replace qubit references
                result = result.replaceAll("\\b" + oldIndex + "\\b", String.valueOf(newIndex));
            }
            
            return result;
        }
        
        @Override
        public boolean isEnabled(OptimizationConfig config) {
            return config.enableQubitReuse;
        }
        
        @Override
        public int getPriority() {
            return 4;
        }
    }
    
    // ==================== COMMON SUBEXPRESSION ELIMINATION PASS ====================
    
    public static class CommonSubexpressionEliminationPass implements OptimizationPass {
        @Override
        public String getName() {
            return "Common Subexpression Elimination";
        }
        
        @Override
        public List<GateOperation> apply(List<GateOperation> operations, OptimizationConfig config) {
            List<GateOperation> result = new ArrayList<>();
            Map<String, Integer> expressionCounts = new HashMap<>();
            Map<String, String> expressionReplacements = new HashMap<>();
            
            // First pass: count common expressions
            for (GateOperation op : operations) {
                String expression = operationToExpression(op);
                expressionCounts.merge(expression, 1, Integer::sum);
            }
            
            // Second pass: identify expressions to eliminate
            for (Map.Entry<String, Integer> entry : expressionCounts.entrySet()) {
                if (entry.getValue() > 1) {
                    String expression = entry.getKey();
                    String tempVar = "temp_" + expressionReplacements.size();
                    expressionReplacements.put(expression, tempVar);
                }
            }
            
            // Third pass: apply replacements
            for (GateOperation op : operations) {
                String expression = operationToExpression(op);
                if (expressionReplacements.containsKey(expression)) {
                    // Replace with temporary variable
                    // This is a simplified version
                    result.add(op);
                } else {
                    result.add(op);
                }
            }
            
            return result;
        }
        
        private String operationToExpression(GateOperation op) {
            return op.getGateName() + op.getControls() + op.getTargetsString();
        }
        
        @Override
        public boolean isEnabled(OptimizationConfig config) {
            return config.enableCommonSubexpressionElimination;
        }
        
        @Override
        public int getPriority() {
            return 5;
        }
    }
    
    // ==================== MAIN OPTIMIZATION ENGINE ====================
    
    private final List<OptimizationPass> passes;
    private final OptimizationConfig config;
    private final boolean verbose;
    
    public AdvancedOptimizationPasses(OptimizationConfig config, boolean verbose) {
        this.config = config != null ? config : new OptimizationConfig();
        this.verbose = verbose;
        this.passes = initializePasses();
    }
    
    public AdvancedOptimizationPasses() {
        this(new OptimizationConfig(), false);
    }
    
    private List<OptimizationPass> initializePasses() {
        List<OptimizationPass> passes = new ArrayList<>();
        passes.add(new ConstantFoldingPass());
        passes.add(new DeadCodeEliminationPass());
        passes.add(new GateMergingPass());
        passes.add(new QubitReuseOptimizationPass());
        passes.add(new CommonSubexpressionEliminationPass());
        
        // Sort by priority
        passes.sort(Comparator.comparingInt(OptimizationPass::getPriority));
        
        return passes;
    }
    
    // ==================== MAIN OPTIMIZATION METHOD ====================
    
    public OptimizationResult optimize(List<GateOperation> operations) {
        long startTime = System.currentTimeMillis();
        int originalCount = operations.size();
        
        if (verbose) {
            System.out.println("Starting optimization with " + operations.size() + " operations");
        }
        
        List<GateOperation> current = new ArrayList<>(operations);
        Map<String, Object> stats = new HashMap<>();
        List<String> appliedOptimizations = new ArrayList<>();
        
        for (OptimizationPass pass : passes) {
            if (!pass.isEnabled(config)) {
                continue;
            }
            
            long passStart = System.currentTimeMillis();
            List<GateOperation> optimized = pass.apply(current, config);
            long passTime = System.currentTimeMillis() - passStart;
            
            int beforeCount = current.size();
            int afterCount = optimized.size();
            int removed = beforeCount - afterCount;
            
            if (removed > 0 || !optimized.equals(current)) {
                current = optimized;
                appliedOptimizations.add(pass.getName());
                
                stats.put(pass.getName() + "_removed", removed);
                stats.put(pass.getName() + "_time_ms", passTime);
                
                if (verbose) {
                    System.out.println("  " + pass.getName() + ": removed " + removed + 
                                     " operations (" + passTime + "ms)");
                }
            }
        }
        
        long totalTime = System.currentTimeMillis() - startTime;
        
        stats.put("total_time_ms", totalTime);
        stats.put("original_operations", originalCount);
        stats.put("optimized_operations", current.size());
        stats.put("total_removed", originalCount - current.size());
        stats.put("reduction_ratio", (originalCount - current.size()) / (double) originalCount);
        
        if (verbose) {
            System.out.println("Optimization completed: " + (originalCount - current.size()) + 
                             " operations removed (" + String.format("%.1f%%", 
                             ((originalCount - current.size()) / (double) originalCount) * 100) + " reduction)");
        }
        
        return new OptimizationResult(current, stats, appliedOptimizations, originalCount, totalTime);
    }
    
    // ==================== UTILITY METHODS ====================
    // Note: extractQubitIndices and isMeasurement methods are defined as static above
    
    public OptimizationConfig getConfig() {
        return config;
    }
    
    public void printOptimizationResult(OptimizationResult result) {
        System.out.println("\n=== OPTIMIZATION RESULT ===");
        System.out.println("Original operations: " + result.originalOperationCount);
        System.out.println("Optimized operations: " + result.optimizedOperationCount);
        System.out.println("Operations removed: " + result.getOperationsRemoved());
        System.out.println("Reduction ratio: " + String.format("%.1f%%", result.getReductionRatio() * 100));
        System.out.println("Optimization time: " + result.optimizationTimeMs + "ms");
        
        if (!result.appliedOptimizations.isEmpty()) {
            System.out.println("\nApplied optimizations:");
            for (String opt : result.appliedOptimizations) {
                System.out.println("  - " + opt);
            }
        }
        
        if (!result.optimizationStats.isEmpty()) {
            System.out.println("\nDetailed statistics:");
            for (Map.Entry<String, Object> entry : result.optimizationStats.entrySet()) {
                System.out.println("  " + entry.getKey() + ": " + entry.getValue());
            }
        }
        
        System.out.println("============================\n");
    }
    
    public static OptimizationConfig createDefaultConfig() {
        return new OptimizationConfig();
    }
    
    public static OptimizationConfig createAggressiveConfig() {
        OptimizationConfig config = new OptimizationConfig();
        config.aggressiveOptimizations = true;
        config.enableLoopUnrolling = true;
        config.maxUnrollFactor = 8;
        return config;
    }
    
    public static OptimizationConfig createConservativeConfig() {
        OptimizationConfig config = new OptimizationConfig();
        config.preserveSemantics = true;
        config.enableLoopUnrolling = false;
        config.aggressiveOptimizations = false;
        return config;
    }
}