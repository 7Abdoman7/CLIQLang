package CLIQ.VQE.Utils;

import java.util.regex.Pattern;
import java.util.regex.Matcher;
import java.util.List;
import java.util.ArrayList;
import java.util.Map;
import java.util.HashMap;
import java.util.Set;
import java.util.HashSet;

/**
 * Advanced parameter counting system for VQE circuits.
 * Handles complex structures including for loops, while loops, macros, defines, and ranges.
 * Simulates circuit expansion to accurately count parameters after all transformations.
 */
public class AdvancedParameterCounter {
    
    // Patterns for different circuit structures
    private static final Pattern FOR_LOOP_PATTERN = Pattern.compile("^for\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
    private static final Pattern FOR_VAR_LOOP_PATTERN = Pattern.compile("^for\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
    private static final Pattern WHILE_LOOP_PATTERN = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MACRO_DEFINE_PATTERN = Pattern.compile("^MACRO\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MACRO_INVOKE_PATTERN = Pattern.compile("^([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*$");
    private static final Pattern DEFINE_PATTERN = Pattern.compile("^DEFINE\\s+(\"[^\"]+\"|[A-Za-z_][A-Za-z0-9_]*)\\s*=\\s*(.+)$", Pattern.CASE_INSENSITIVE);
    private static final Pattern END_PATTERN = Pattern.compile("^(end|endfor|endwhile|endmacro)\\s*$", Pattern.CASE_INSENSITIVE);
    private static final Pattern PARAMETRIC_GATE_PATTERN = Pattern.compile("(?i).*(RX|RY|RZ|PH|RPH).*\\(.*@.*\\).*");
    private static final Pattern PARAMETER_PATTERN = Pattern.compile("@");
    
    /**
     * Result of parameter counting analysis.
     */
    public static class ParameterCountResult {
        private final int totalParameters;
        private final int directParameters;
        private final int loopParameters;
        private final int macroParameters;
        private final Map<String, Integer> breakdown;
        private final List<String> warnings;
        
        public ParameterCountResult(int totalParameters, int directParameters, int loopParameters, 
                                 int macroParameters, Map<String, Integer> breakdown, List<String> warnings) {
            this.totalParameters = totalParameters;
            this.directParameters = directParameters;
            this.loopParameters = loopParameters;
            this.macroParameters = macroParameters;
            this.breakdown = new HashMap<>(breakdown);
            this.warnings = new ArrayList<>(warnings);
        }
        
        // Getters
        public int getTotalParameters() { return totalParameters; }
        public int getDirectParameters() { return directParameters; }
        public int getLoopParameters() { return loopParameters; }
        public int getMacroParameters() { return macroParameters; }
        public Map<String, Integer> getBreakdown() { return new HashMap<>(breakdown); }
        public List<String> getWarnings() { return new ArrayList<>(warnings); }
        
        @Override
        public String toString() {
            StringBuilder sb = new StringBuilder();
            sb.append("Parameter Count Analysis:\n");
            sb.append("  Total Parameters: ").append(totalParameters).append("\n");
            sb.append("  Direct Parameters: ").append(directParameters).append("\n");
            sb.append("  Loop Parameters: ").append(loopParameters).append("\n");
            sb.append("  Macro Parameters: ").append(macroParameters).append("\n");
            
            if (!breakdown.isEmpty()) {
                sb.append("  Breakdown:\n");
                for (Map.Entry<String, Integer> entry : breakdown.entrySet()) {
                    sb.append("    ").append(entry.getKey()).append(": ").append(entry.getValue()).append("\n");
                }
            }
            
            if (!warnings.isEmpty()) {
                sb.append("  Warnings:\n");
                for (String warning : warnings) {
                    sb.append("    - ").append(warning).append("\n");
                }
            }
            
            return sb.toString();
        }
    }
    
    /**
     * Counts parameters in a circuit with complex structure analysis.
     * 
     * @param circuitTemplate The circuit template string
     * @return ParameterCountResult with detailed analysis
     */
    public static ParameterCountResult countParameters(String circuitTemplate) {
        if (circuitTemplate == null || circuitTemplate.trim().isEmpty()) {
            return new ParameterCountResult(0, 0, 0, 0, new HashMap<>(), new ArrayList<>());
        }
        
        // Parse circuit into lines
        String[] lines = circuitTemplate.split("\\r?\\n");
        
        // Track macros and defines
        Map<String, MacroDefinition> macros = new HashMap<>();
        Map<String, String> defines = new HashMap<>();
        
        // First pass: collect macro and define definitions
        firstPassAnalysis(lines, macros, defines);
        
        // Second pass: count parameters with expansion simulation
        return secondPassParameterCounting(lines, macros, defines);
    }
    
    /**
     * First pass: collect macro and define definitions.
     */
    private static void firstPassAnalysis(String[] lines, Map<String, MacroDefinition> macros, Map<String, String> defines) {
        for (int i = 0; i < lines.length; i++) {
            String line = lines[i].trim();
            
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            
            // Check for macro definition
            Matcher macroMatcher = MACRO_DEFINE_PATTERN.matcher(line);
            if (macroMatcher.matches()) {
                String macroName = macroMatcher.group(1);
                String macroArgs = macroMatcher.group(2);
                
                // Find macro body
                List<String> macroBody = new ArrayList<>();
                int depth = 1;
                i++; // Skip to next line after macro definition
                
                while (i < lines.length && depth > 0) {
                    String bodyLine = lines[i].trim();
                    
                    if (END_PATTERN.matcher(bodyLine).matches()) {
                        depth--;
                        if (depth == 0) {
                            break;
                        }
                    } else if (MACRO_DEFINE_PATTERN.matcher(bodyLine).matches() || 
                               FOR_LOOP_PATTERN.matcher(bodyLine).matches() ||
                               WHILE_LOOP_PATTERN.matcher(bodyLine).matches()) {
                        depth++;
                    }
                    
                    if (depth > 0) {
                        macroBody.add(bodyLine);
                    }
                    i++;
                }
                
                macros.put(macroName, new MacroDefinition(macroName, macroArgs, macroBody));
                continue;
            }
            
            // Check for define
            Matcher defineMatcher = DEFINE_PATTERN.matcher(line);
            if (defineMatcher.matches()) {
                String defineKey = defineMatcher.group(1).replace("\"", "");
                String defineValue = defineMatcher.group(2).trim();
                defines.put(defineKey, defineValue);
            }
        }
    }
    
    /**
     * Second pass: count parameters with expansion simulation.
     */
    private static ParameterCountResult secondPassParameterCounting(String[] lines, 
                                                                  Map<String, MacroDefinition> macros, 
                                                                  Map<String, String> defines) {
        int directParameters = 0;
        int loopParameters = 0;
        int macroParameters = 0;
        Map<String, Integer> breakdown = new HashMap<>();
        List<String> warnings = new ArrayList<>();
        
        for (int i = 0; i < lines.length; i++) {
            String line = lines[i].trim();
            
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            
            // Apply defines first
            line = applyDefines(line, defines);
            
            // Check for for loop
            Matcher forMatcher = FOR_LOOP_PATTERN.matcher(line);
            Matcher forVarMatcher = FOR_VAR_LOOP_PATTERN.matcher(line);
            
            if (forMatcher.matches() || forVarMatcher.matches()) {
                int loopIterations = extractLoopIterations(line, forMatcher, forVarMatcher);
                
                // Find loop body
                List<String> loopBody = new ArrayList<>();
                int depth = 1;
                i++; // Skip to next line after for statement
                
                while (i < lines.length && depth > 0) {
                    String bodyLine = lines[i].trim();
                    
                    if (END_PATTERN.matcher(bodyLine).matches()) {
                        depth--;
                        if (depth == 0) {
                            break;
                        }
                    } else if (FOR_LOOP_PATTERN.matcher(bodyLine).matches() || 
                               FOR_VAR_LOOP_PATTERN.matcher(bodyLine).matches() ||
                               WHILE_LOOP_PATTERN.matcher(bodyLine).matches() ||
                               MACRO_DEFINE_PATTERN.matcher(bodyLine).matches()) {
                        depth++;
                    }
                    
                    if (depth > 0) {
                        loopBody.add(bodyLine);
                    }
                    i++;
                }
                
                // Count parameters in loop body and multiply by iterations
                int loopBodyParams = countParametersInLines(loopBody, macros, defines);
                int totalLoopParams = loopBodyParams * loopIterations;
                loopParameters += totalLoopParams;
                
                breakdown.put("for_loop_" + i, totalLoopParams);
                warnings.add("For loop at line " + (i - loopBody.size()) + " expands to " + 
                            loopIterations + " iterations with " + loopBodyParams + " parameters each");
                continue;
            }
            
            // Check for while loop
            Matcher whileMatcher = WHILE_LOOP_PATTERN.matcher(line);
            if (whileMatcher.matches()) {
                // For while loops, we estimate based on condition or use a default
                int estimatedIterations = estimateWhileIterations(whileMatcher.group(1));
                
                // Find loop body
                List<String> loopBody = new ArrayList<>();
                int depth = 1;
                i++; // Skip to next line after while statement
                
                while (i < lines.length && depth > 0) {
                    String bodyLine = lines[i].trim();
                    
                    if (END_PATTERN.matcher(bodyLine).matches()) {
                        depth--;
                        if (depth == 0) {
                            break;
                        }
                    } else if (FOR_LOOP_PATTERN.matcher(bodyLine).matches() || 
                               FOR_VAR_LOOP_PATTERN.matcher(bodyLine).matches() ||
                               WHILE_LOOP_PATTERN.matcher(bodyLine).matches() ||
                               MACRO_DEFINE_PATTERN.matcher(bodyLine).matches()) {
                        depth++;
                    }
                    
                    if (depth > 0) {
                        loopBody.add(bodyLine);
                    }
                    i++;
                }
                
                // Count parameters in loop body and multiply by estimated iterations
                int loopBodyParams = countParametersInLines(loopBody, macros, defines);
                int totalLoopParams = loopBodyParams * estimatedIterations;
                loopParameters += totalLoopParams;
                
                breakdown.put("while_loop_" + i, totalLoopParams);
                warnings.add("While loop at line " + (i - loopBody.size()) + 
                            " estimated at " + estimatedIterations + " iterations with " + 
                            loopBodyParams + " parameters each (estimated)");
                continue;
            }
            
            // Check for macro invocation
            Matcher macroInvokeMatcher = MACRO_INVOKE_PATTERN.matcher(line);
            if (macroInvokeMatcher.matches()) {
                String macroName = macroInvokeMatcher.group(1);
                if (macros.containsKey(macroName)) {
                    MacroDefinition macro = macros.get(macroName);
                    int macroParams = countParametersInLines(macro.body, macros, defines);
                    macroParameters += macroParams;
                    
                    breakdown.put("macro_" + macroName, macroParams);
                    warnings.add("Macro '" + macroName + "' at line " + i + 
                                " expands to " + macroParams + " parameters");
                }
                continue;
            }
            
            // Count direct parameters in regular gates
            if (PARAMETRIC_GATE_PATTERN.matcher(line).matches()) {
                int lineParams = countParametersInLine(line);
                directParameters += lineParams;
            }
        }
        
        int totalParameters = directParameters + loopParameters + macroParameters;
        
        return new ParameterCountResult(totalParameters, directParameters, loopParameters, 
                                    macroParameters, breakdown, warnings);
    }
    
    /**
     * Counts parameters in a list of lines.
     */
    private static int countParametersInLines(List<String> lines, Map<String, MacroDefinition> macros, 
                                           Map<String, String> defines) {
        int count = 0;
        for (String line : lines) {
            line = applyDefines(line.trim(), defines);
            
            // Handle nested macro invocations
            Matcher macroInvokeMatcher = MACRO_INVOKE_PATTERN.matcher(line);
            if (macroInvokeMatcher.matches()) {
                String macroName = macroInvokeMatcher.group(1);
                if (macros.containsKey(macroName)) {
                    MacroDefinition macro = macros.get(macroName);
                    count += countParametersInLines(macro.body, macros, defines);
                    continue;
                }
            }
            
            // Count parameters in parametric gates
            if (PARAMETRIC_GATE_PATTERN.matcher(line).matches()) {
                count += countParametersInLine(line);
            }
        }
        return count;
    }
    
    /**
     * Counts parameters in a single line.
     */
    private static int countParametersInLine(String line) {
        Matcher matcher = PARAMETER_PATTERN.matcher(line);
        int count = 0;
        while (matcher.find()) {
            count++;
        }
        return count;
    }
    
    /**
     * Applies define substitutions to a line.
     */
    private static String applyDefines(String line, Map<String, String> defines) {
        String result = line;
        for (Map.Entry<String, String> define : defines.entrySet()) {
            result = result.replace(define.getKey(), define.getValue());
        }
        return result;
    }
    
    /**
     * Extracts loop iterations from for loop statement.
     */
    private static int extractLoopIterations(String line, Matcher forMatcher, Matcher forVarMatcher) {
        if (forMatcher.matches()) {
            String iterText = forMatcher.group(1).trim();
            try {
                return Integer.parseInt(iterText);
            } catch (NumberFormatException e) {
                return 1; // Default fallback
            }
        } else if (forVarMatcher.matches()) {
            String iterableSpec = forVarMatcher.group(2).trim();
            
            // Handle range expressions like "range(5)" or "0..4"
            if (iterableSpec.contains("range")) {
                Matcher rangeMatcher = Pattern.compile("range\\s*\\(\\s*(\\d+)\\s*\\)").matcher(iterableSpec);
                if (rangeMatcher.matches()) {
                    try {
                        return Integer.parseInt(rangeMatcher.group(1));
                    } catch (NumberFormatException e) {
                        return 1;
                    }
                }
            }
            
            // Handle range expressions like "0..4"
            Matcher rangeMatcher2 = Pattern.compile("(\\d+)\\.\\.(\\d+)").matcher(iterableSpec);
            if (rangeMatcher2.matches()) {
                try {
                    int start = Integer.parseInt(rangeMatcher2.group(1));
                    int end = Integer.parseInt(rangeMatcher2.group(2));
                    return end - start + 1;
                } catch (NumberFormatException e) {
                    return 1;
                }
            }
            
            // Handle comma-separated lists
            String[] parts = iterableSpec.split(",");
            return parts.length;
        }
        
        return 1; // Default fallback
    }
    
    /**
     * Estimates while loop iterations based on condition.
     */
    private static int estimateWhileIterations(String condition) {
        // Simple heuristic-based estimation
        condition = condition.toLowerCase().trim();
        
        // Look for numeric comparisons
        if (condition.contains("<") || condition.contains(">")) {
            Matcher numMatcher = Pattern.compile("\\d+").matcher(condition);
            int maxNum = 0;
            while (numMatcher.find()) {
                try {
                    int num = Integer.parseInt(numMatcher.group());
                    maxNum = Math.max(maxNum, num);
                } catch (NumberFormatException e) {
                    // Ignore
                }
            }
            return Math.max(1, maxNum);
        }
        
        // Default estimation for unknown conditions
        return 10;
    }
    
    /**
     * Macro definition container.
     */
    private static class MacroDefinition {
        final String name;
        final String args;
        final List<String> body;
        
        MacroDefinition(String name, String args, List<String> body) {
            this.name = name;
            this.args = args;
            this.body = new ArrayList<>(body);
        }
    }
}