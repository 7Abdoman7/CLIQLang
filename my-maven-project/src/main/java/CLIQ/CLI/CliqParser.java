package CLIQ.CLI;
import Engine.*;

import java.io.File;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.HashSet;
import java.util.Set;
 
public class CliqParser {
    
    // ==================== INSTANCE VARIABLES ====================
    
    private final List<String> lines;
    private final Map<String, String> definitions = new LinkedHashMap<>();
    // Store parsed macro definitions: name -> definition
    private final Map<String, MacroDefinition> macros = new LinkedHashMap<>();
    
    // Noise configuration parameters
    private double noiseDepolarization = 0.0;
    private double gateFidelity = 1.0;
    private double dampingProbability = 0.0;
    private double phaseFlipProbability = 0.0;
    private double bitFlipProbability = 0.0;
    private double measurementError = 0.0;
    
    // VQE Mode flag
    private final boolean vqeMode;

    
    private static final int DEFAULT_WHILE_MAX_ITER = 10000;
    
    // Scoping for temporary definition overrides (used by WITH blocks)
    private final Deque<Map<String, String>> definitionPrevStack = new ArrayDeque<>();
    private final Deque<Set<String>> definitionAbsentStack = new ArrayDeque<>();
    
    // ==================== CONSTRUCTOR ====================
    
    public CliqParser(File cliqFile) throws Exception {
        this(cliqFile, false);
    }
    
    public CliqParser(File cliqFile, boolean vqeMode) throws Exception {
        this.lines = Files.readAllLines(cliqFile.toPath());
        this.vqeMode = vqeMode;
        // Initialize mathlib for parsing
        new Mathlib();
    }

    public CliqParser(List<String> lines) {
        this(lines, false);
    }

    public CliqParser(List<String> lines, boolean vqeMode) {
        this.lines = new ArrayList<>(lines);
        this.vqeMode = vqeMode;
        // Initialize mathlib for parsing
        new Mathlib();
    }
    
    // ==================== MAIN PARSING METHOD ====================
    
    public Circuit parse() throws Exception {
        Map<String, Matrix> customMatrices = new LinkedHashMap<>();
        List<GateOperation> operations = new ArrayList<>();
        
        // ==================== REGEX PATTERNS ====================
        
        // Patterns for DEFINE statements:
        // 1) Legacy: DEFINE "string" = value
        // 2) Preferred: DEFINE IDENTIFIER = value
        Pattern defineQuotedPattern = Pattern.compile("^DEFINE\\s+\"([^\"]+)\"\\s*=\\s*(.+)\\s*$");
        Pattern defineIdentPattern = Pattern.compile("^DEFINE\\s+([a-zA-Z_][a-zA-Z0-9_]*)\\s*=\\s*(.+)\\s*$");
        
        // Noise configuration patterns
        Pattern noiseDepPattern = Pattern.compile("^NOISE\\s+DEP\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern noiseFidPattern = Pattern.compile("^NOISE\\s+FID\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern noiseDampPattern = Pattern.compile("^NOISE\\s+DAMP\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern noisePhaseFlipPattern = Pattern.compile("^NOISE\\s+PHASEFLIP\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern noiseBitFlipPattern = Pattern.compile("^NOISE\\s+BITFLIP\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern noiseMeasErrorPattern = Pattern.compile("^NOISE\\s+MEAS_ERROR\\s*=\\s*(.+)\\s*$", Pattern.CASE_INSENSITIVE);
        
        // Updated matrix pattern - requires MATRIX: prefix before matrix definition
        // Format: MATRIX: name = [matrix_elements]
        Pattern matrixPattern = Pattern.compile("^MATRIX:\\s*([a-zA-Z_][a-zA-Z0-9_]*)\\s*=\\s*(\\[.*)");
        
        // Updated operation pattern to handle measurement and other special operations
        Pattern operationPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
        // MEASURE keyword for measurement operations
        Pattern measureKeywordPattern = Pattern.compile("^MEASURE\\s+(\\[.*?\\])\\s*$", Pattern.CASE_INSENSITIVE);
        
        // Pattern for parametric gates like Ph(pi/4), Rx(2*pi), etc.
        Pattern parametricGatePattern = Pattern.compile("^([A-Za-z]+)\\(([^)]+)\\)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$");
        
        // Pattern for ORACLE gates: ORACLE [input_qubits] [output_qubit] [marked_states]
        Pattern oraclePattern = Pattern.compile("^ORACLE\\s+(\\[.*?\\])\\s+(\\[.*?\\])\\s+(\\[.*?\\])\\s*$");
        
        // For loop patterns
        Pattern forLoopStartPattern = Pattern.compile("^for\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$");
        // New: variable-based for loop: for <var> [ ... ]:
        Pattern forLoopVarStartPattern = Pattern.compile("^for\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$");
        // Support both legacy 'end' and new 'endfor'
        Pattern forLoopEndPattern = Pattern.compile("^(end|endfor)\\s*$", Pattern.CASE_INSENSITIVE);
        
        // Conditional patterns - support both legacy 'end' and new 'endif'
        Pattern conditionalStartPattern = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$");
        Pattern conditionalEndPattern = Pattern.compile("^(end|endif)\\s*$", Pattern.CASE_INSENSITIVE);
        
        // While patterns
        Pattern whileStartPattern = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        // Support both legacy 'end' and new 'endwhile'
        Pattern whileEndPattern = Pattern.compile("^(end|endwhile)\\s*$", Pattern.CASE_INSENSITIVE);

        // WITH block pattern for temporary definitions
        Pattern withStartPattern = Pattern.compile("^WITH\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern withEndPattern = Pattern.compile("^(end|endwith)\\s*$", Pattern.CASE_INSENSITIVE);

        // Macro patterns
        Pattern macroStartPattern = Pattern.compile("^MACRO\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern macroEndPattern = Pattern.compile("^(end|endmacro)\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern macroInvokePattern = Pattern.compile("^([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*$");
        
        // Loop control statements
        Pattern breakPattern = Pattern.compile("^break\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern continuePattern = Pattern.compile("^continue\\s*$", Pattern.CASE_INSENSITIVE);
        

        
        // ==================== MAIN PARSING LOOP ====================
        
        int lineNumber = 0;
        int i = 0;
        while (i < lines.size()) {
            lineNumber = i + 1;
            String line = stripInlineComment(lines.get(i)).trim();
            
            if (line.isEmpty() || line.startsWith("#")) {
                i++;
                continue;
            }
            


            // Check for DEFINE statements
            Matcher defineQuotedMatcher = defineQuotedPattern.matcher(line);
            Matcher defineIdentMatcher = defineIdentPattern.matcher(line);
            
            if (defineQuotedMatcher.matches()) {
                String key = defineQuotedMatcher.group(1);
                String value = defineQuotedMatcher.group(2).trim();
                definitions.put(key, value);
                System.out.println("Defined: " + key + " = " + value);
                i++;
                continue;
            }
            
            if (defineIdentMatcher.matches()) {
                String key = defineIdentMatcher.group(1);
                String value = defineIdentMatcher.group(2).trim();
                definitions.put(key, value);
                System.out.println("Defined: " + key + " = " + value);
                i++;
                continue;
            }

            // Check for NOISE configuration statements
            Matcher noiseDepMatcher = noiseDepPattern.matcher(line);
            if (noiseDepMatcher.matches()) {
                String valueStr = noiseDepMatcher.group(1).trim();
                noiseDepolarization = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Noise depolarization set to: " + noiseDepolarization);
                i++;
                continue;
            }

            Matcher noiseFidMatcher = noiseFidPattern.matcher(line);
            if (noiseFidMatcher.matches()) {
                String valueStr = noiseFidMatcher.group(1).trim();
                gateFidelity = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Gate fidelity set to: " + gateFidelity);
                i++;
                continue;
            }

            Matcher noiseDampMatcher = noiseDampPattern.matcher(line);
            if (noiseDampMatcher.matches()) {
                String valueStr = noiseDampMatcher.group(1).trim();
                dampingProbability = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Damping probability set to: " + dampingProbability);
                i++;
                continue;
            }

            Matcher noisePhaseFlipMatcher = noisePhaseFlipPattern.matcher(line);
            if (noisePhaseFlipMatcher.matches()) {
                String valueStr = noisePhaseFlipMatcher.group(1).trim();
                phaseFlipProbability = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Phase flip probability set to: " + phaseFlipProbability);
                i++;
                continue;
            }

            Matcher noiseBitFlipMatcher = noiseBitFlipPattern.matcher(line);
            if (noiseBitFlipMatcher.matches()) {
                String valueStr = noiseBitFlipMatcher.group(1).trim();
                bitFlipProbability = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Bit flip probability set to: " + bitFlipProbability);
                i++;
                continue;
            }

            Matcher noiseMeasErrorMatcher = noiseMeasErrorPattern.matcher(line);
            if (noiseMeasErrorMatcher.matches()) {
                String valueStr = noiseMeasErrorMatcher.group(1).trim();
                measurementError = MatrixExpressionEvaluator.evaluateExpression(applyDefinitions(valueStr)).re();
                System.out.println("Measurement error set to: " + measurementError);
                i++;
                continue;
            }

            // Apply string substitutions to enable defines in control structures too
            String processedLineForControl = applyDefinitions(line);

            // WITH scoped definitions
            Matcher withStartMatcher = withStartPattern.matcher(processedLineForControl);
            if (withStartMatcher.matches()) {
                String assigns = withStartMatcher.group(1).trim();
                Map<String, String> overrides = parseAssignments(assigns, lineNumber);

                // Push overrides
                pushDefinitionOverrides(overrides);

                // Collect the WITH body
                List<String> withBody = new ArrayList<>();
                int startLine = lineNumber;
                i++; // move to next line after WITH
                int nestedLevel = 0;
                while (i < lines.size()) {
                    String bodyLine = stripInlineComment(lines.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) { i++; continue; }

                    String bodyProcessed = applyDefinitions(bodyLine);
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartPattern.matcher(bodyProcessed).matches() ||
                        withStartPattern.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }

                    Matcher endMatcher = Pattern.compile("^end\\s*$", Pattern.CASE_INSENSITIVE).matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break;
                        } else {
                            nestedLevel--;
                        }
                    }

                    withBody.add(bodyLine);
                    i++;
                }

                if (i >= lines.size()) {
                    popDefinitionOverrides();
                    throw new Exception("WITH block starting at line " + startLine + " is missing 'end' statement");
                }

                // Expand the WITH body with current overrides in place
                expandLoopBodyWithLocals(withBody, startLine, operations, customMatrices,
                                         matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                         conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                         new LinkedHashMap<String, String>());

                // Pop overrides
                popDefinitionOverrides();

                i++; // past 'end'
                continue;
            }

            // Check for MACRO definition
            Matcher macroStartMatcher = macroStartPattern.matcher(line);
            if (macroStartMatcher.matches()) {
                String macroName = macroStartMatcher.group(1).trim();
                String argsStr = macroStartMatcher.group(2).trim();
                
                // Parse arguments
                List<String> args = new ArrayList<>();
                if (!argsStr.isEmpty()) {
                    String[] argParts = argsStr.split(",");
                    for (String arg : argParts) {
                        args.add(arg.trim());
                    }
                }
                
                // Collect macro body
                List<String> macroBody = new ArrayList<>();
                int startLine = lineNumber;
                i++; // Move to next line
                
                while (i < lines.size()) {
                    String bodyLine = stripInlineComment(lines.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }
                    
                    Matcher endMatcher = macroEndPattern.matcher(bodyLine);
                    if (endMatcher.matches()) {
                        break;
                    }
                    
                    macroBody.add(bodyLine);
                    i++;
                }
                
                if (i >= lines.size()) {
                    throw new Exception("Macro definition '" + macroName + "' starting at line " + startLine + " is missing 'end' statement");
                }
                
                // Store macro definition
                macros.put(macroName, new MacroDefinition(macroName, args, macroBody, startLine));
                System.out.println("Defined Macro: " + macroName);
                
                i++; // Move past 'end'
                continue;
            }

            // Check for conditional start
            Matcher conditionalStartMatcher = conditionalStartPattern.matcher(processedLineForControl);
            if (conditionalStartMatcher.matches()) {
                if (vqeMode) {
                    throw new Exception("Conditional 'if' statements are not allowed in VQE mode (line " + lineNumber + ")");
                }
                String condition = conditionalStartMatcher.group(1).trim();
                
                // Find matching end (handle nested conditionals and for loops)
                List<String> conditionalBody = new ArrayList<>();
                int startLine = lineNumber;
                i++; // Move to next line after if statement
                int nestedLevel = 0;
                
                while (i < lines.size()) {
                    String bodyLine = stripInlineComment(lines.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }
                    
                    // Check for nested if statements, for loops, or while loops
                    if (conditionalStartPattern.matcher(applyDefinitions(bodyLine)).matches() || 
                        forLoopStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        forLoopVarStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        whileStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        withStartPattern.matcher(applyDefinitions(bodyLine)).matches()) {
                        nestedLevel++;
                    }
                    
                    Matcher endMatcher = conditionalEndPattern.matcher(applyDefinitions(bodyLine));
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break; // Found end of current conditional
                        } else {
                            nestedLevel--; // End of nested conditional or loop
                        }
                    }
                    
                    // Store body with definitions applied so conditionals can use DEFINEs
                    conditionalBody.add(applyDefinitions(bodyLine));
                    i++;
                }
                
                if (i >= lines.size()) {
                    throw new Exception("Conditional starting at line " + startLine + " is missing 'end' statement");
                }
                
                // Validate conditional block's structure
                if (!validateConditionalBody(conditionalBody)) {
                    throw new Exception("Invalid syntax within the conditional block starting at line " + startLine);
                }
                
                operations.add(new ConditionalOperation(condition, conditionalBody, startLine));
                
                i++; // Move past 'end'
                continue;
            }
            
            // Check for while loop start
            Matcher whileStartMatcher = whileStartPattern.matcher(processedLineForControl);
            if (whileStartMatcher.matches()) {
                if (vqeMode) {
                    throw new Exception("Control flow 'while' loops are not allowed in VQE mode (line " + lineNumber + ")");
                }
                String condition = whileStartMatcher.group(1).trim();
                List<String> whileBody = new ArrayList<>();
                int startLine = lineNumber;
                i++; // move to next line after while
                int nestedLevel = 0;
                while (i < lines.size()) {
                    String bodyLine = stripInlineComment(lines.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) { i++; continue; }

                    if (conditionalStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        forLoopStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        forLoopVarStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        whileStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        withStartPattern.matcher(applyDefinitions(bodyLine)).matches()) {
                        nestedLevel++;
                    }

                    Matcher endMatcher = whileEndPattern.matcher(applyDefinitions(bodyLine));
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break;
                        } else {
                            nestedLevel--;
                        }
                    }

                    whileBody.add(applyDefinitions(bodyLine));
                    i++;
                }

                if (i >= lines.size()) {
                    throw new Exception("While loop starting at line " + startLine + " is missing 'end' statement");
                }

                if (!validateWhileBody(whileBody)) {
                    throw new Exception("Invalid syntax within the while block starting at line " + startLine);
                }

                operations.add(new WhileOperation(condition, whileBody, startLine, DEFAULT_WHILE_MAX_ITER));
                i++; // past 'end'
                continue;
            }
            
            // Check for for loop start (variable-based first, then legacy count-based)
            Matcher forLoopVarStartMatcher = forLoopVarStartPattern.matcher(processedLineForControl);
            if (forLoopVarStartMatcher.matches()) {
                String loopVarName = forLoopVarStartMatcher.group(1).trim();
                String iterableSpec = forLoopVarStartMatcher.group(2).trim();

                // Find matching end with an improved nested structure handler
                List<String> loopBody = new ArrayList<>();
                int startLine = lineNumber;
                i++; // Move to next line after for statement
                int nestedLevel = 0;

                while (i < lines.size()) {
                    String bodyLine = stripInlineComment(lines.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }

                    if (conditionalStartPattern.matcher(applyDefinitions(bodyLine)).matches() || 
                        forLoopStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        forLoopVarStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        whileStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
                        withStartPattern.matcher(applyDefinitions(bodyLine)).matches()) {
                        nestedLevel++;
                    }

                    Matcher endMatcher = forLoopEndPattern.matcher(applyDefinitions(bodyLine));
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break; // Found end of current loop
                        } else {
                            nestedLevel--; // End of nested conditional or loop
                        }
                    }

                    loopBody.add(bodyLine);
                    i++;
                }

                if (i >= lines.size()) {
                    throw new Exception("For loop starting at line " + startLine + " is missing 'end' statement");
                }

                // Validate loop block's structure
                if (!validateLoopBody(loopBody)) {
                    throw new Exception("Invalid syntax within the loop block starting at line " + startLine);
                }

                // Parse iterable values (range, list, or identifier)
                List<String> iterableValues = parseIterableValues(iterableSpec);

                for (int iterIndex = 0; iterIndex < iterableValues.size(); iterIndex++) {
                    String iterValue = iterableValues.get(iterIndex);
                    Map<String, String> localVars = new LinkedHashMap<>();
                    localVars.put(loopVarName, iterValue);
                    // Insert an informational no-op for visibility
                    operations.add(new InfoOperation("[for] " + loopVarName + "=" + iterValue + " (iteration " + (iterIndex + 1) + "/" + iterableValues.size() + ")", startLine + iterIndex));
                    // Expand the loop body with local variable substitution
                    expandLoopBodyWithLocals(loopBody,
                                             startLine + iterIndex * loopBody.size(),
                                             operations,
                                             customMatrices,
                                             matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                             conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                             localVars);
                }

                i++; // Move past 'end'
                continue;
            }
            
            // Legacy: for [n]:
            Matcher forLoopStartMatcher = forLoopStartPattern.matcher(processedLineForControl);
            if (forLoopStartMatcher.matches()) {
                String iterText = forLoopStartMatcher.group(1).trim();
                int iterations;
                try {
                    iterations = Integer.parseInt(iterText);
                } catch (NumberFormatException e) {
                    throw new Exception("Invalid iteration count '" + iterText + "' in for loop at line " + lineNumber);
                }
                
// Find matching end with an improved nested structure handler
List<String> loopBody = new ArrayList<>();
int startLine = lineNumber;
i++; // Move to next line after for statement
int nestedLevel = 0;

while (i < lines.size()) {
    String bodyLine = stripInlineComment(lines.get(i)).trim();
    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
        i++;
        continue;
    }
    
    // Check for nested if statements or for/while loops
    if (conditionalStartPattern.matcher(applyDefinitions(bodyLine)).matches() || 
        forLoopStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
        forLoopVarStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
        whileStartPattern.matcher(applyDefinitions(bodyLine)).matches() ||
        withStartPattern.matcher(applyDefinitions(bodyLine)).matches()) {
        nestedLevel++;
    }
    
    Matcher endMatcher = forLoopEndPattern.matcher(applyDefinitions(bodyLine));
    if (endMatcher.matches()) {
        if (nestedLevel == 0) {
            break; // Found end of current loop
        } else {
            nestedLevel--; // End of nested conditional or loop
        }
    }
    
    loopBody.add(bodyLine);
    i++;
}
                 
                 if (i >= lines.size()) {
                     throw new Exception("For loop starting at line " + startLine + " is missing 'end' statement");
                 }
                 
                 // Validate loop block's structure
                 if (!validateLoopBody(loopBody)) {
                     throw new Exception("Invalid syntax within the loop block starting at line " + startLine);
                 }
 
                 for (int iter = 0; iter < iterations; iter++) {
                     // Insert an informational no-op for visibility
                     operations.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, startLine + iter));
                     // Expand the loop body, handling nested structures
                     expandLoopBody(loopBody, startLine + iter * loopBody.size(), operations, customMatrices,
                                  matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                  conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern);
                 }
                 
                 i++; // Move past 'end'
                 continue;
             }
             
            // Macro invocation: NAME [args]
            Matcher macroInvokeMatcher = macroInvokePattern.matcher(line);
            if (macroInvokeMatcher.matches()) {
                String maybeName = macroInvokeMatcher.group(1).trim();
                if (macros.containsKey(maybeName)) {
                    MacroDefinition def = macros.get(maybeName);
                    String argsStr = macroInvokeMatcher.group(2).trim();

                    // Support named or positional arguments
                    Map<String, String> varMap = parseMacroArguments(argsStr, def, lineNumber);

                    // Substitute parameters in body lines, then expand like a loop body
                    List<String> substituted = new ArrayList<>();
                    for (String bodyLine : def.body) {
                        String replaced = substituteParams(bodyLine, varMap);
                        // Apply DEFINEs after variable substitution
                        replaced = applyDefinitions(replaced);
                        substituted.add(replaced);
                    }

                    // Reuse expansion logic for nested constructs
                    expandLoopBody(substituted, lineNumber, operations, customMatrices,
                                   matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                   conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern);

                    i++;
                    continue;
                }
            }

            // Check for loop control statements
            Matcher breakMatcher = breakPattern.matcher(line);
            Matcher continueMatcher = continuePattern.matcher(line);
            if (breakMatcher.matches()) {
                operations.add(new GateOperation("BREAK", "[]", "[]", lineNumber));
                i++;
                continue;
            }
            if (continueMatcher.matches()) {
                operations.add(new GateOperation("CONTINUE", "[]", "[]", lineNumber));
                i++;
                continue;
            }

            // Apply string substitutions before parsing operations
            String processedLine = applyDefinitions(line);
            
            // Parse regular operations
            parseOperation(processedLine, lineNumber, operations, customMatrices, 
                          matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern);
            i++;
        }
        

  
  // Validate overall structure
  for (GateOperation operation : operations) {
      if (operation instanceof ConditionalOperation) {
          ConditionalOperation co = (ConditionalOperation) operation;
          if (!validateConditionalBody(co.getConditionalBody())) {
              throw new Exception("Invalid nested structure in conditional starting at line " + co.getLineNumber());
          }
      }
  }
  
  // Calculate qubit count based on all operations
  int qubitCount = calculateQubitCount(operations);
  return new Circuit(operations, customMatrices, qubitCount, 
                    noiseDepolarization, gateFidelity, dampingProbability,
                    phaseFlipProbability, bitFlipProbability, measurementError);
     }
     
    private String applyDefinitions(String line) {
        // Fixed-point expansion of DEFINEs with an iteration cap to resolve nested references
        final int MAX_PASSES = 10;
        String previous = null;
        String current = line;
        int passes = 0;
        do {
            previous = current;
            current = applyDefinitionsOnce(current);
            passes++;
        } while (!current.equals(previous) && passes < MAX_PASSES);
        if (!current.equals(previous)) {
            System.err.println("Warning: Definition expansion reached maximum iterations (" + MAX_PASSES + ") for line: " + line);
        }
        return current;
    }

    // Apply one pass of DEFINE substitution and arithmetic evaluation
    private String applyDefinitionsOnce(String line) {
        String result = line;

        // First, handle arithmetic operations on identifiers (e.g., IDENTIFIER+1, IDENTIFIER-1)
        result = applyArithmeticOnIdentifiers(result);

        // Then apply regular definitions
        for (Map.Entry<String, String> entry : definitions.entrySet()) {
            String key = entry.getKey();
            String value = entry.getValue();
            if (key == null || key.isEmpty()) continue;

            // Token-aware replacement: replace standalone identifiers (word boundaries)
            // If key contains only identifier chars, use \bKEY\b, else fall back to plain replace
            if (key.matches("[a-zA-Z_][a-zA-Z0-9_]*")) {
                result = result.replaceAll("\\b" + Pattern.quote(key) + "\\b", Matcher.quoteReplacement(value));
            } else {
                result = result.replace(key, value);
            }
        }

        // Finally, evaluate arithmetic expressions in brackets like T[4 - 1]
        result = evaluateArithmeticInBrackets(result);

        return result;
    }
    
    /**
     * Apply arithmetic operations on identifiers (e.g., IDENTIFIER+1, IDENTIFIER-1)
     * This allows expressions like LIST_QUBITS-1 without defining separate identifiers
     */
    private String applyArithmeticOnIdentifiers(String line) {
        // First handle index extraction from ranges (e.g., LIST_QUBITS[-1], LIST_QUBITS[end])
        line = applyRangeIndexExtraction(line);
        
        // Then handle arithmetic operations (e.g., IDENTIFIER+1, IDENTIFIER-1)
        Pattern arithmeticPattern = Pattern.compile("\\b([a-zA-Z_][a-zA-Z0-9_]*)\\s*([+-])\\s*(\\d+)\\b");
        Matcher matcher = arithmeticPattern.matcher(line);
        StringBuffer result = new StringBuffer();
        
        // Track warnings to avoid duplicates
        Set<String> warnedExpressions = new HashSet<>();
        
        while (matcher.find()) {
            String identifier = matcher.group(1);
            String operator = matcher.group(2);
            String number = matcher.group(3);
            
            // Check if the identifier is defined
            if (definitions.containsKey(identifier)) {
                String identifierValue = definitions.get(identifier);
                
                try {
                    // Try to evaluate the arithmetic expression
                    String arithmeticExpr = identifierValue + operator + number;
                    String resultValue = evaluateArithmeticWithRange(arithmeticExpr);
                    
                    // Replace with the result
                    matcher.appendReplacement(result, resultValue);
                } catch (Exception e) {
                    // If arithmetic fails, keep the original expression
                    // This might happen if the identifier value is not a simple number
                    String warningKey = identifier + operator + number;
                    if (!warnedExpressions.contains(warningKey)) {
                        System.err.println("Warning: Could not evaluate arithmetic expression '" + 
                                         identifier + operator + number + "' with value '" + identifierValue + "': " + e.getMessage());
                        warnedExpressions.add(warningKey);
                    }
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
    
    /**
     * Apply index extraction from ranges (e.g., LIST_QUBITS[-1], LIST_QUBITS[end])
     */
    private String applyRangeIndexExtraction(String line) {
        // Pattern to match IDENTIFIER[index] where index can be a number, -1, or 'end'
        Pattern indexPattern = Pattern.compile("\\b([a-zA-Z_][a-zA-Z0-9_]*)\\[([^\\]]+)\\]");
        Matcher matcher = indexPattern.matcher(line);
        StringBuffer result = new StringBuffer();
        
        // Track warnings to avoid duplicates
        Set<String> warnedExpressions = new HashSet<>();
        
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
                    String warningKey = identifier + "[" + index + "]";
                    if (!warnedExpressions.contains(warningKey)) {
                        System.err.println("Warning: Could not extract index '" + index + 
                                         "' from '" + identifier + "' with value '" + identifierValue + "': " + e.getMessage());
                        warnedExpressions.add(warningKey);
                    }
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
    
    /**
     * Extract a specific index from a range expression
     */
    private String extractIndexFromRange(String rangeValue, String index) throws Exception {
        // Resolve identifiers and simple arithmetic inside the range() value first
        String resolved = resolveDefinitionValue(rangeValue);

        // Handle range(n) expressions
        Pattern rangePattern = Pattern.compile("range\\((\\d+)\\)");
        Matcher rangeMatcher = rangePattern.matcher(resolved);
        
        if (rangeMatcher.matches()) {
            int rangeSize = Integer.parseInt(rangeMatcher.group(1));
            int extractedIndex = parseIndex(index, rangeSize);
            
            if (extractedIndex < 0 || extractedIndex >= rangeSize) {
                throw new Exception("Index " + extractedIndex + " out of bounds for range(" + rangeSize + ")");
            }
            
            return String.valueOf(extractedIndex);
        }
        
        // Handle range(start, end) expressions
        Pattern rangeStartEndPattern = Pattern.compile("range\\((\\d+)\\s*,\\s*(\\d+)\\)");
        Matcher rangeStartEndMatcher = rangeStartEndPattern.matcher(resolved);
        
        if (rangeStartEndMatcher.matches()) {
            int start = Integer.parseInt(rangeStartEndMatcher.group(1));
            int end = Integer.parseInt(rangeStartEndMatcher.group(2));
            int rangeSize = end - start;
            int extractedIndex = parseIndex(index, rangeSize);
            
            if (extractedIndex < 0 || extractedIndex >= rangeSize) {
                throw new Exception("Index " + extractedIndex + " out of bounds for range(" + start + ", " + end + ")");
            }
            
            return String.valueOf(start + extractedIndex);
        }
        
        throw new Exception("Not a range expression: " + rangeValue);
    }
    
    /**
     * Parse an index value, supporting -1, 'end', and regular numbers
     */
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
    
    /**
     * Resolve identifiers from DEFINEs inside a value string and simplify range() arguments
     * without invoking full definition machinery to avoid recursive range-index extraction.
     * Example: "range(NUM_QUBITS-1)" with NUM_QUBITS=4 -> "range(3)".
     */
    private String resolveDefinitionValue(String value) {
        if (value == null) return null;
        String current = value;

        // Iteratively substitute identifier tokens using the definitions map
        final int MAX_PASSES = 10;
        int passes = 0;
        boolean changed;
        do {
            String before = current;
            // Replace identifier tokens (word boundaries) only
            for (Map.Entry<String, String> e : definitions.entrySet()) {
                String k = e.getKey();
                String v = e.getValue();
                if (k == null || k.isEmpty()) continue;
                if (k.matches("[A-Za-z_][A-Za-z0-9_]*")) {
                    current = current.replaceAll("\\b" + Pattern.quote(k) + "\\b", Matcher.quoteReplacement(v));
                } else {
                    current = current.replace(k, v);
                }
            }
            changed = !current.equals(before);
            passes++;
        } while (changed && passes < MAX_PASSES);

        // Simplify range() argument(s) if they became arithmetic expressions
        // Find all occurrences of range(<args>) and try to evaluate args to integers
        Pattern rangeCall = Pattern.compile("range\\(([^)]*)\\)");
        Matcher m = rangeCall.matcher(current);
        StringBuffer sb = new StringBuffer();
        while (m.find()) {
            String inside = m.group(1).trim();
            String replacement = "range(" + simplifyRangeArgsToInts(inside) + ")";
            m.appendReplacement(sb, Matcher.quoteReplacement(replacement));
        }
        m.appendTail(sb);
        return sb.toString();
    }

    // Convert the comma-separated inside of range(...) into concrete integer args when possible
    private String simplifyRangeArgsToInts(String inside) {
        if (inside == null || inside.isEmpty()) return inside;
        String[] parts = inside.split(",");
        if (parts.length == 1) {
            Integer a = tryEvalInt(parts[0].trim());
            return a != null ? Integer.toString(a) : parts[0].trim();
        } else if (parts.length >= 2) {
            Integer a = tryEvalInt(parts[0].trim());
            Integer b = tryEvalInt(parts[1].trim());
            String sa = a != null ? Integer.toString(a) : parts[0].trim();
            String sb = b != null ? Integer.toString(b) : parts[1].trim();
            if (parts.length == 2) return sa + "," + sb;
            // If a step is present, try to evaluate as well
            Integer c = tryEvalInt(parts[2].trim());
            String sc = c != null ? Integer.toString(c) : parts[2].trim();
            return sa + "," + sb + "," + sc;
        }
        return inside;
    }

    // Try to evaluate a simple integer expression; returns null if not evaluable
    private Integer tryEvalInt(String expr) {
        if (expr == null) return null;
        String s = expr.trim();
        if (s.matches("-?\\d+")) {
            try { return Integer.parseInt(s); } catch (Exception ignore) { return null; }
        }
        try {
            double v = evaluateSimpleArithmetic(s);
            int iv = (int) Math.round(v);
            if (Math.abs(v - iv) < 1e-9) return iv;
        } catch (Exception ignore) {}
        return null;
    }

    /**
     * Evaluate arithmetic expressions including range() expressions
     */
    private String evaluateArithmeticWithRange(String expr) throws Exception {
        expr = expr.trim();
        
        // Handle range() expressions like range(4)-1 -> range(3)
        Pattern rangePattern = Pattern.compile("range\\((\\d+)\\)\\s*([+-])\\s*(\\d+)");
        Matcher rangeMatcher = rangePattern.matcher(expr);
        if (rangeMatcher.matches()) {
            int rangeValue = Integer.parseInt(rangeMatcher.group(1));
            String operator = rangeMatcher.group(2);
            int number = Integer.parseInt(rangeMatcher.group(3));
            
            int result;
            if (operator.equals("+")) {
                result = rangeValue + number;
            } else {
                result = rangeValue - number;
            }
            
            if (result < 0) {
                throw new Exception("Range result cannot be negative: " + result);
            }
            
            return "range(" + result + ")";
        }
        
        // Handle simple arithmetic expressions like "5+1", "10-3"
        double result = evaluateSimpleArithmetic(expr);
        return String.valueOf((int)result);
    }
    
    /**
     * Evaluate simple arithmetic expressions like "5+1", "10-3"
     */
    private double evaluateSimpleArithmetic(String expr) throws Exception {
        expr = expr.trim();
        
        // Handle addition
        if (expr.contains("+")) {
            String[] parts = expr.split("\\+", 2);
            if (parts.length == 2) {
                double left = Double.parseDouble(parts[0].trim());
                double right = Double.parseDouble(parts[1].trim());
                return left + right;
            }
        }
        
        // Handle subtraction
        if (expr.contains("-") && !expr.startsWith("-")) {
            int lastMinus = expr.lastIndexOf("-");
            if (lastMinus > 0) {
                String left = expr.substring(0, lastMinus);
                String right = expr.substring(lastMinus + 1);
                return Double.parseDouble(left.trim()) - Double.parseDouble(right.trim());
            }
        }
        
        // If no operator found, just return the number
        return Double.parseDouble(expr);
    }
    
    /**
     * Evaluate arithmetic expressions in brackets like T[4 - 1] -> T[3]
     */
    private String evaluateArithmeticInBrackets(String line) {
        // Pattern to match expressions like T[4 - 1], U[2 + 3], etc.
        Pattern bracketPattern = Pattern.compile("\\[([^\\]]*[+\\-*/][^\\]]*)\\]");
        Matcher matcher = bracketPattern.matcher(line);
        StringBuffer result = new StringBuffer();
        
        while (matcher.find()) {
            String expression = matcher.group(1).trim();
            try {
                // Evaluate the arithmetic expression
                double value = evaluateSimpleArithmetic(expression);
                // Replace with the evaluated result
                matcher.appendReplacement(result, "[" + (int)value + "]");
            } catch (Exception e) {
                // If evaluation fails, keep the original expression
                matcher.appendReplacement(result, matcher.group(0));
            }
        }
        matcher.appendTail(result);
        
        return result.toString();
    }
    
    // Strip inline comments starting with '#'
    private String stripInlineComment(String line) {
        if (line == null) return null;
        int hashIndex = line.indexOf('#');
        if (hashIndex >= 0) {
            return line.substring(0, hashIndex);
        }
        return line;
    }
    
    // Perform token-aware substitution of macro parameters
    private String substituteParams(String line, Map<String, String> varMap) {
        String result = line;
        for (Map.Entry<String, String> e : varMap.entrySet()) {
            String k = e.getKey();
            String v = e.getValue();
            if (k == null || k.isEmpty()) continue;
            result = result.replaceAll("\\b" + Pattern.quote(k) + "\\b", Matcher.quoteReplacement(v));
        }
        return result;
    }

    // Parse assignments like "A=1, B=range(4)" into a map
    private Map<String, String> parseAssignments(String assigns, int lineNumber) throws Exception {
        Map<String, String> result = new LinkedHashMap<>();
        if (assigns == null || assigns.trim().isEmpty()) return result;
        String[] parts = assigns.split(",");
        for (String p : parts) {
            String s = p.trim();
            if (s.isEmpty()) continue;
            int eq = s.indexOf('=');
            if (eq <= 0 || eq == s.length() - 1) {
                throw new Exception("Invalid assignment '" + s + "' at line " + lineNumber + ". Expected NAME=VALUE");
            }
            String key = s.substring(0, eq).trim();
            String value = s.substring(eq + 1).trim();
            if (!key.matches("[A-Za-z_][A-Za-z0-9_]*")) {
                throw new Exception("Invalid identifier '" + key + "' in assignment at line " + lineNumber);
            }
            result.put(key, value);
        }
        return result;
    }

    // Push overrides into current definitions with restoration info captured
    private void pushDefinitionOverrides(Map<String, String> overrides) {
        Map<String, String> prevValues = new LinkedHashMap<>();
        Set<String> absentKeys = new HashSet<>();
        for (Map.Entry<String, String> e : overrides.entrySet()) {
            String key = e.getKey();
            if (definitions.containsKey(key)) {
                prevValues.put(key, definitions.get(key));
            } else {
                absentKeys.add(key);
            }
            definitions.put(key, e.getValue());
        }
        definitionPrevStack.push(prevValues);
        definitionAbsentStack.push(absentKeys);
    }

    // Pop overrides and restore previous definitions
    private void popDefinitionOverrides() {
        if (definitionPrevStack.isEmpty() || definitionAbsentStack.isEmpty()) return;
        Map<String, String> prevValues = definitionPrevStack.pop();
        Set<String> absentKeys = definitionAbsentStack.pop();
        // Restore previous values
        for (Map.Entry<String, String> e : prevValues.entrySet()) {
            definitions.put(e.getKey(), e.getValue());
        }
        // Remove keys that were absent before
        for (String k : absentKeys) {
            definitions.remove(k);
        }
    }

    // Parse macro arguments supporting positional or named style
    private Map<String, String> parseMacroArguments(String argsStr, MacroDefinition def, int lineNumber) throws Exception {
        Map<String, String> varMap = new LinkedHashMap<>();
        if (argsStr == null || argsStr.isEmpty()) {
            if (!def.parameters.isEmpty()) {
                throw new Exception("Macro '" + def.name + "' expects " + def.parameters.size() + " args but got 0 at line " + lineNumber);
            }
            return varMap;
        }

        boolean hasEquals = argsStr.contains("=");
        if (hasEquals) {
            // Named arguments
            Map<String, String> assigns = parseAssignments(argsStr, lineNumber);
            // Validate names and map to parameters
            for (String param : def.parameters) {
                if (assigns.containsKey(param)) {
                    varMap.put(param, assigns.get(param));
                } else {
                    throw new Exception("Missing required named argument '" + param + "' for macro '" + def.name + "' at line " + lineNumber);
                }
            }
            // Extra unexpected names
            for (String name : assigns.keySet()) {
                if (!def.parameters.contains(name)) {
                    throw new Exception("Unknown argument name '" + name + "' for macro '" + def.name + "' at line " + lineNumber);
                }
            }
        } else {
            // Positional arguments
            List<String> actuals = new ArrayList<>();
            for (String a : argsStr.split(",")) {
                String val = a.trim();
                if (!val.isEmpty()) actuals.add(val);
            }
            if (actuals.size() != def.parameters.size()) {
                throw new Exception("Macro '" + def.name + "' expects " + def.parameters.size() + " args but got " + actuals.size() + " at line " + lineNumber);
            }
            for (int ai = 0; ai < def.parameters.size(); ai++) {
                varMap.put(def.parameters.get(ai), actuals.get(ai));
            }
        }
        return varMap;
    }
 
    /**
     * Parse a line from within a loop body - can contain nested conditionals and for loops
     */
    private void parseLoopBodyLine(String line, int lineNumber, List<GateOperation> operations,
                                  Map<String, Matrix> customMatrices, Pattern matrixPattern,
                                  Pattern operationPattern, Pattern parametricGatePattern,
                                  Pattern measureKeywordPattern,
                                  Pattern conditionalStartPattern, Pattern conditionalEndPattern,
                                  Pattern forLoopStartPattern, Pattern forLoopEndPattern) throws Exception {
        line = stripInlineComment(line).trim();
        
        // Check for conditional start
        Matcher conditionalStartMatcher = conditionalStartPattern.matcher(line);
        if (conditionalStartMatcher.matches()) {
            String condition = conditionalStartMatcher.group(1).trim();
            
        // For nested structures in loop bodies, we need to handle them by creating sub-parsers
        // This is a simplified approach - in practice, you might want to implement a more robust solution
        List<String> conditionalBody = new ArrayList<>();
        operations.add(new ConditionalOperation(condition, conditionalBody, lineNumber));
        return;
        }
        
        // Check for for loop start
        Matcher forLoopStartMatcher = forLoopStartPattern.matcher(line);
        if (forLoopStartMatcher.matches()) {
            // This is a nested for loop - we need to expand it inline
            // We'll handle this by parsing the nested structure recursively
            return; // Skip the for loop line itself, let the outer loop handle expansion
        }

        // Check for while start (handled at a higher level for full body extraction)
        Pattern whileStartPattern = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        if (whileStartPattern.matcher(line).matches()) {
            return;
        }
        
        // Otherwise, parse as regular operation
        parseOperation(line, lineNumber, operations, customMatrices, matrixPattern,
                      operationPattern, parametricGatePattern, measureKeywordPattern);
    }
    
    /**
     * Helper method to parse a single operation line
     */
    private void parseOperation(String line, int lineNumber, List<GateOperation> operations, 
                              Map<String, Matrix> customMatrices, Pattern matrixPattern, 
                              Pattern operationPattern, Pattern parametricGatePattern,
                              Pattern measureKeywordPattern) throws Exception {
        // Check for measurement operation using MEASURE keyword
        Matcher measureKeywordMatcher = measureKeywordPattern.matcher(line);
        if (measureKeywordMatcher.matches()) {
            if (vqeMode) {
                throw new Exception("Measurement gates ('MEASURE') are not allowed in VQE mode (line " + lineNumber + ")");
            }
            String targets = measureKeywordMatcher.group(1).trim();
            operations.add(new GateOperation("MEASUREMENT", null, targets, lineNumber));
            return;
        }
        
        // Check for matrix definition
        Matcher matrixMatcher = matrixPattern.matcher(line);
        if (matrixMatcher.matches()) {
            String name = matrixMatcher.group(1);
            String matrixStr = matrixMatcher.group(2);
            
            try {
                Matrix matrix = parseComplexMatrix(matrixStr);
                customMatrices.put(name, matrix);
                ExpressionParser.fireMathlibEvent(name, null, "current circuit", matrix, MathlibEvent.ADD);
            } catch (Exception e) {
                throw new Exception("Syntax error in matrix definition on line " + lineNumber + ": " + e.getMessage());
            }
            return;
        }
        
        // Check for ORACLE pattern first - support both decimal [1,2,3] and binary b[001,010,111] formats
        Pattern oraclePattern = Pattern.compile("^ORACLE\\s+(\\[.*?\\])\\s+(\\[.*?\\])\\s+(b?\\[.*?\\])\\s*$");
        Matcher oracleMatcher = oraclePattern.matcher(line);
        if (oracleMatcher.matches()) {
            String inputQubits = oracleMatcher.group(1).trim();
            String outputQubit = oracleMatcher.group(2).trim();
            String markedStatesStr = oracleMatcher.group(3).trim();
            
            try {
                // Parse marked states (support both decimal and binary formats)
                List<Integer> markedStates = parseMarkedStates(markedStatesStr);
                
                // Create the oracle operation
                OracleOperation oracleOp = new OracleOperation(inputQubits, outputQubit, markedStates, lineNumber);
                
                // Decompose the oracle into CNOT gates for efficiency
                List<GateOperation> cnotGates = oracleOp.generateCNOTGates();
                operations.addAll(cnotGates);
                
                return;
                
            } catch (Exception e) {
                throw new Exception("Error parsing ORACLE on line " + lineNumber + ": " + e.getMessage());
            }
        }
        
        // Check for parametric gate pattern first (Ph(pi/4), Rx(2*pi), etc.)
        Matcher parametricMatcher = parametricGatePattern.matcher(line);
        if (parametricMatcher.matches()) {
            String gateName = parametricMatcher.group(1).trim();
            String angleExpr = parametricMatcher.group(2).trim();
            String controls = parametricMatcher.group(3).trim();
            String targets = parametricMatcher.group(4).trim();
            
            try {
                // Check if this is a VQE parameter expression
                boolean isVQEParameter = angleExpr.equals("@") || angleExpr.startsWith("@");
                
                if (isVQEParameter && !vqeMode) {
                    throw new Exception("Rotation gates with '@' parameters are only allowed in VQE mode (line " + lineNumber + ")");
                }

                double angleRadians;
                if (isVQEParameter) {
                    // For VQE parameters, use 0.0 as placeholder during parsing
                    // The actual parameter values will be substituted by ParameterManager
                    angleRadians = 0.0;
                } else {
                    // Parse regular angle expressions
                    angleRadians = AngleParser.parseAngle(angleExpr);
                }
                
                // Create the appropriate matrix based on gate type
                Matrix gateMatrix = createParametricGateMatrix(gateName, angleRadians, lineNumber);
                
                // Generate a unique name for this gate matrix
                String uniqueGateName;
                if (isVQEParameter) {
                    // Preserve the parameter expression in the name for VQE
                    // This ensures GateOperation.toString() outputs something like "Rx(@)" 
                    // which is required for ParameterManager to detect parameters
                    uniqueGateName = gateName + "(" + angleExpr + ")";
                } else {
                    uniqueGateName = gateName + "(" + AngleParser.formatAngle(angleRadians) + ")"; // Use standard format
                }
                
                // Store the matrix in customMatrices
                customMatrices.put(uniqueGateName, gateMatrix);
                ExpressionParser.fireMathlibEvent(uniqueGateName, null, "current circuit", gateMatrix, MathlibEvent.ADD);
                
                // Add the gate operation using the unique name
                operations.add(new GateOperation(uniqueGateName, controls, targets, lineNumber));
                
                return;
                
            } catch (IllegalArgumentException e) {
                throw new Exception("Invalid angle expression in " + gateName + " on line " + lineNumber + ": " + e.getMessage());
            }
        }
        
        // Check for regular operation pattern with two brackets (controls and targets)
        Matcher operationMatcher = operationPattern.matcher(line);
        if (operationMatcher.matches()) {
            String gateName = operationMatcher.group(1).trim();
            String controls = operationMatcher.group(2).trim();
            String targets = operationMatcher.group(3).trim();
            operations.add(new GateOperation(gateName, controls, targets, lineNumber));
            return;
        }
        
        // Check for operation pattern with only one bracket (treat as targets with empty controls)
        Pattern singleBracketPattern = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*$");
        Matcher singleBracketMatcher = singleBracketPattern.matcher(line);
        if (singleBracketMatcher.matches()) {
            String gateName = singleBracketMatcher.group(1).trim();
            String targets = singleBracketMatcher.group(2).trim();
            
            // Reject ! measurement syntax
            if (gateName.equals("!")) {
                throw new Exception("Invalid measurement syntax '![" + targets.substring(1) + "]' on line " + lineNumber + ". Use 'MEASURE " + targets + "' instead.");
            }
            
            operations.add(new GateOperation(gateName, "[]", targets, lineNumber));
        } else {
            System.err.println("Warning: Unrecognized syntax on line " + lineNumber + ": " + line);
        }
    }
    
    /**
     * Validate the structure of a conditional body
     */
    private boolean validateConditionalBody(List<String> conditionalBody) {
        int nestedLevel = 0;
        for (String line : conditionalBody) {
            if (line.matches("^if\\s+.*:\\s*$") ||
                line.matches("^for\\s*\\[.*\\]\\s*:\\s*$") ||
                line.matches("^for\\s+[A-Za-z_][A-Za-z0-9_]*\\s*\\[.*\\]\\s*:\\s*$") ||
                line.matches("^while\\s+.*:\\s*$") ||
                line.matches("^WITH\\s+.*:\\s*$")) {
                nestedLevel++;
            }
            if (line.matches("^end\\s*$")) {
                if (nestedLevel == 0) return false;
                nestedLevel--;
            }
        }
        return nestedLevel == 0;
    }

    /**
     * Validate the structure of a loop body
     */
    private boolean validateLoopBody(List<String> loopBody) {
        int nestedLevel = 0;
        for (String line : loopBody) {
            if (line.matches("^if\\s+.*:\\s*$") ||
                line.matches("^for\\s*\\[.*\\]\\s*:\\s*$") ||
                line.matches("^for\\s+[A-Za-z_][A-Za-z0-9_]*\\s*\\[.*\\]\\s*:\\s*$") ||
                line.matches("^while\\s+.*:\\s*$") ||
                line.matches("^WITH\\s+.*:\\s*$")) {
                nestedLevel++;
            }
            if (line.matches("^(end|endfor)\\s*$") || line.matches("^(END|ENDFOR)\\s*$")) {
                if (nestedLevel == 0) return false;
                nestedLevel--;
            }
        }
        return nestedLevel == 0;
    }
 
    private boolean validateWhileBody(List<String> whileBody) {
        return validateLoopBody(whileBody);
    }
 
    /**
     * Expand a loop body recursively, handling nested loops and conditionals
     */
    private void expandLoopBody(List<String> loopBody, int baseLineNumber, List<GateOperation> operations,
                               Map<String, Matrix> customMatrices, Pattern matrixPattern,
                               Pattern operationPattern, Pattern parametricGatePattern,
                               Pattern measureKeywordPattern,
                               Pattern conditionalStartPattern, Pattern conditionalEndPattern,
                               Pattern forLoopStartPattern, Pattern forLoopEndPattern) throws Exception {
        // Wrapper without local vars
        expandLoopBodyWithLocals(loopBody, baseLineNumber, operations, customMatrices,
                                 matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                 conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                 new LinkedHashMap<String, String>());
    }

    // New: expand with local variable substitutions
    private void expandLoopBodyWithLocals(List<String> loopBody, int baseLineNumber, List<GateOperation> operations,
                                          Map<String, Matrix> customMatrices, Pattern matrixPattern,
                                          Pattern operationPattern, Pattern parametricGatePattern,
                                          Pattern measureKeywordPattern,
                                          Pattern conditionalStartPattern, Pattern conditionalEndPattern,
                                          Pattern forLoopStartPattern, Pattern forLoopEndPattern,
                                          Map<String, String> localVars) throws Exception {
        
        int i = 0;
        int currentLineNumber = baseLineNumber;
        
        // Local pattern for variable-based for loops
        Pattern forLoopVarStartPattern = Pattern.compile("^for\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$");
        Pattern whileStartLocal = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        Pattern endLocal = Pattern.compile("^end\\s*$", Pattern.CASE_INSENSITIVE);
        // Local macro invocation pattern
        Pattern macroInvokePatternLocal = Pattern.compile("^([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*$");
        // Local WITH pattern
        Pattern withStartLocal = Pattern.compile("^WITH\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE);
        
        while (i < loopBody.size()) {
            String line = stripInlineComment(loopBody.get(i)).trim();
            String substituted = substituteParams(line, localVars);
            String processed = applyDefinitions(substituted);
            currentLineNumber = baseLineNumber + i;
            
            if (line.isEmpty() || line.startsWith("#")) {
                i++;
                continue;
            }
            
            // Expand macro invocation inside loops
            Matcher macroInvokeMatcher = macroInvokePatternLocal.matcher(processed);
            if (macroInvokeMatcher.matches()) {
                String maybeName = macroInvokeMatcher.group(1).trim();
                if (macros.containsKey(maybeName)) {
                    MacroDefinition def = macros.get(maybeName);
                    String argsStr = macroInvokeMatcher.group(2).trim();

                    Map<String, String> varMap = parseMacroArguments(argsStr, def, currentLineNumber);

                    List<String> substitutedBody = new ArrayList<>();
                    for (String bodyLine : def.body) {
                        // First apply macro param substitution, then loop locals, then DEFINEs
                        String replaced = substituteParams(bodyLine, varMap);
                        replaced = substituteParams(replaced, localVars);
                        replaced = applyDefinitions(replaced);
                        substitutedBody.add(replaced);
                    }

                    // Expand the substituted macro body in place
                    expandLoopBodyWithLocals(substitutedBody, currentLineNumber, operations, customMatrices,
                                              matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                              conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                              localVars);
                    i++;
                    continue;
                }
            }
            
            // WITH inside loops
            Matcher withStartMatcher = withStartLocal.matcher(processed);
            if (withStartMatcher.matches()) {
                String assigns = withStartMatcher.group(1).trim();
                Map<String, String> overrides = parseAssignments(assigns, currentLineNumber);
                pushDefinitionOverrides(overrides);

                // Find matching end and collect body
                List<String> nestedWithBody = new ArrayList<>();
                i++; // move to next line after WITH
                int nestedLevel = 0;
                while (i < loopBody.size()) {
                    String bodyLine = stripInlineComment(loopBody.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) { i++; continue; }

                    String bodyProcessed = applyDefinitions(substituteParams(bodyLine, localVars));
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() || 
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartLocal.matcher(bodyProcessed).matches() ||
                        withStartLocal.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }

                    Matcher endMatcher = endLocal.matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break;
                        } else {
                            nestedLevel--;
                        }
                    }

                    nestedWithBody.add(bodyProcessed);
                    i++;
                }

                if (i >= loopBody.size()) {
                    popDefinitionOverrides();
                    throw new Exception("WITH block starting at line " + currentLineNumber + " within loop is missing 'end' statement");
                }

                // Expand nested WITH body
                expandLoopBodyWithLocals(nestedWithBody, currentLineNumber, operations, customMatrices,
                                 matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                 conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                 localVars);

                popDefinitionOverrides();
                i++; // past 'end'
                continue;
            }
            
            // Check for nested conditional start
            Matcher conditionalStartMatcher = conditionalStartPattern.matcher(processed);
            if (conditionalStartMatcher.matches()) {
                if (vqeMode) {
                    throw new Exception("Conditional 'if' statements are not allowed in VQE mode (line " + currentLineNumber + ")");
                }
                String condition = conditionalStartMatcher.group(1).trim();
                
                // Find matching end for this conditional within the loop body
                List<String> conditionalBody = new ArrayList<>();
                i++; // Move to next line after if statement
                int nestedLevel = 0;
                
                while (i < loopBody.size()) {
                    String bodyLine = stripInlineComment(loopBody.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }
                    
                    // Check for nested structures
                    String bodyProcessed = applyDefinitions(substituteParams(bodyLine, localVars));
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() || 
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartLocal.matcher(bodyProcessed).matches() ||
                        withStartLocal.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }
                    
                    Matcher endMatcher = conditionalEndPattern.matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break; // Found end of current conditional
                        } else {
                            nestedLevel--; // End of nested structure
                        }
                    }
                    
                    // Store body with substitutions/definitions applied so nested conditionals use vars/DEFINEs
                    conditionalBody.add(bodyProcessed);
                    i++;
                }
                
                if (i >= loopBody.size()) {
                    throw new Exception("Conditional starting at line " + currentLineNumber + " within loop is missing 'end' statement");
                }
                
                // Add the conditional operation
                operations.add(new ConditionalOperation(condition, conditionalBody, currentLineNumber));
                
                i++; // Move past 'end'
                continue;
            }
            
            // Check for nested for loop start (legacy count-based)
            Matcher forLoopStartMatcher = forLoopStartPattern.matcher(processed);
            if (forLoopStartMatcher.matches()) {
                int iterations = Integer.parseInt(forLoopStartMatcher.group(1).trim());
                
                // Find matching end for this nested loop
                List<String> nestedLoopBody = new ArrayList<>();
                i++; // Move to next line after for statement
                int nestedLevel = 0;
                
                while (i < loopBody.size()) {
                    String bodyLine = stripInlineComment(loopBody.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }
                    
                    String bodyProcessed = applyDefinitions(substituteParams(bodyLine, localVars));
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() || 
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartLocal.matcher(bodyProcessed).matches() ||
                        withStartLocal.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }
                    
                    Matcher endMatcher = forLoopEndPattern.matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break; // Found end of current loop
                        } else {
                            nestedLevel--; // End of nested structure
                        }
                    }
                    
                    // Store body with substitutions/definitions applied so nested loops use vars/DEFINEs
                    nestedLoopBody.add(applyDefinitions(substituteParams(bodyLine, localVars)));
                    i++;
                }
                
                if (i >= loopBody.size()) {
                    throw new Exception("Nested for loop starting at line " + currentLineNumber + " is missing 'end' statement");
                }
                
                // Expand the nested loop
                for (int iter = 0; iter < iterations; iter++) {
                    operations.add(new InfoOperation("[for] iteration " + (iter + 1) + "/" + iterations, currentLineNumber + iter));
                    expandLoopBodyWithLocals(nestedLoopBody, currentLineNumber + iter * nestedLoopBody.size(), operations, customMatrices,
                                 matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                 conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                 localVars);
                }
                
                i++; // Move past 'end'
                continue;
            }

            // Check for nested for loop start (variable-based)
            Matcher forLoopVarStartMatcher = forLoopVarStartPattern.matcher(processed);
            if (forLoopVarStartMatcher.matches()) {
                String varName = forLoopVarStartMatcher.group(1).trim();
                String iterableSpec = forLoopVarStartMatcher.group(2).trim();

                // Find matching end for this nested loop
                List<String> nestedLoopBody = new ArrayList<>();
                i++; // Move to next line after for statement
                int nestedLevel = 0;
                
                while (i < loopBody.size()) {
                    String bodyLine = stripInlineComment(loopBody.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) {
                        i++;
                        continue;
                    }
                    
                    String bodyProcessed = applyDefinitions(substituteParams(bodyLine, localVars));
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() || 
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartLocal.matcher(bodyProcessed).matches() ||
                        withStartLocal.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }
                    
                    Matcher endMatcher = forLoopEndPattern.matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break; // Found end of current loop
                        } else {
                            nestedLevel--; // End of nested structure
                        }
                    }
                    
                    nestedLoopBody.add(bodyLine); // keep raw; substitution happens per-iteration
                    i++;
                }

                if (i >= loopBody.size()) {
                    throw new Exception("Nested for loop starting at line " + currentLineNumber + " is missing 'end' statement");
                }

                List<String> iterableValues = parseIterableValues(iterableSpec);
                for (int iterIndex = 0; iterIndex < iterableValues.size(); iterIndex++) {
                    String iterValue = iterableValues.get(iterIndex);
                    Map<String, String> extendedLocals = new LinkedHashMap<>(localVars);
                    extendedLocals.put(varName, iterValue);
                    operations.add(new InfoOperation("[for] " + varName + "=" + iterValue + " (iteration " + (iterIndex + 1) + "/" + iterableValues.size() + ")", currentLineNumber + iterIndex));
                    expandLoopBodyWithLocals(nestedLoopBody, currentLineNumber + iterIndex * nestedLoopBody.size(), operations, customMatrices,
                                 matrixPattern, operationPattern, parametricGatePattern, measureKeywordPattern,
                                 conditionalStartPattern, conditionalEndPattern, forLoopStartPattern, forLoopEndPattern,
                                 extendedLocals);
                }

                i++; // Move past 'end'
                continue;
            }
 
            // Check for nested while loop start
            Matcher whileStartMatcher2 = whileStartLocal.matcher(processed);
            if (whileStartMatcher2.matches()) {
                if (vqeMode) {
                    throw new Exception("Control flow 'while' loops are not allowed in VQE mode (line " + currentLineNumber + ")");
                }
                String condition = whileStartMatcher2.group(1).trim();
                List<String> nestedWhileBody = new ArrayList<>();
                i++; // move to next line after while
                int nestedLevel = 0;
                while (i < loopBody.size()) {
                    String bodyLine = stripInlineComment(loopBody.get(i)).trim();
                    if (bodyLine.isEmpty() || bodyLine.startsWith("#")) { i++; continue; }

                    String bodyProcessed = applyDefinitions(substituteParams(bodyLine, localVars));
                    if (conditionalStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopStartPattern.matcher(bodyProcessed).matches() ||
                        forLoopVarStartPattern.matcher(bodyProcessed).matches() ||
                        whileStartLocal.matcher(bodyProcessed).matches() ||
                        withStartLocal.matcher(bodyProcessed).matches()) {
                        nestedLevel++;
                    }

                    Matcher endMatcher = endLocal.matcher(bodyProcessed);
                    if (endMatcher.matches()) {
                        if (nestedLevel == 0) {
                            break;
                        } else {
                            nestedLevel--;
                        }
                    }

                    nestedWhileBody.add(bodyProcessed);
                    i++;
                }

                if (i >= loopBody.size()) {
                    throw new Exception("Nested while loop starting at line " + currentLineNumber + " is missing 'end' statement");
                }

                operations.add(new WhileOperation(condition, nestedWhileBody, currentLineNumber, DEFAULT_WHILE_MAX_ITER));
                i++; // past 'end'
                continue;
            }
            
            // Apply substitutions/definitions before parsing regular operation
            String processedLine = applyDefinitions(substituteParams(line, localVars));
            
            // Parse regular operation
            parseOperation(processedLine, currentLineNumber, operations, customMatrices, matrixPattern,
                          operationPattern, parametricGatePattern, measureKeywordPattern);
            i++;
        }
    }

    /**
     * Create a matrix for parametric gates
     */
    private Matrix createParametricGateMatrix(String gateName, double angleRadians, int lineNumber) throws Exception {
        switch (gateName.toUpperCase()) {
            case "PH":
                // Phase gate: [exp(i*δ) 0; 0 exp(i*δ)]
                return createPhaseMatrix(angleRadians);
                
            case "RPH":
                // Relative phase gate: [1 0; 0 exp(i*δ)]
                return createRelativePhaseMatrix(angleRadians);
                
            case "RX":
                // X rotation gate: [cos(θ/2) -i*sin(θ/2); -i*sin(θ/2) cos(θ/2)]
                return createRxMatrix(angleRadians);
                
            case "RY":
                // Y rotation gate: [cos(θ/2) -sin(θ/2); sin(θ/2) cos(θ/2)]
                return createRyMatrix(angleRadians);
                
            case "RZ":
                // Z rotation gate: [exp(-i*θ/2) 0; 0 exp(i*θ/2)]
                return createRzMatrix(angleRadians);
                
            default:
                throw new Exception("Unsupported parametric gate: " + gateName + " on line " + lineNumber);
        }
    }
    
    private Matrix createPhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        // Create exp(i*angle) = cos(angle) + i*sin(angle)
        Complex phase = new Complex((float)Math.cos(angle), (float)Math.sin(angle));
        matrix.setElement(0, 0, phase);
        matrix.setElement(0, 1, new Complex(0, 0));
        matrix.setElement(1, 0, new Complex(0, 0));
        matrix.setElement(1, 1, phase);
        return matrix;
    }
    
    private Matrix createRelativePhaseMatrix(double angle) {
        Matrix matrix = new Matrix(2, 2);
        // Create exp(i*angle) = cos(angle) + i*sin(angle)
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
        // Create exp(-i*θ/2) = cos(-θ/2) + i*sin(-θ/2)
        Complex negPhase = new Complex((float)Math.cos(-halfAngle), (float)Math.sin(-halfAngle));
        // Create exp(i*θ/2) = cos(θ/2) + i*sin(θ/2)
        Complex posPhase = new Complex((float)Math.cos(halfAngle), (float)Math.sin(halfAngle));
        
        matrix.setElement(0, 0, negPhase);
        matrix.setElement(0, 1, new Complex(0, 0));
        matrix.setElement(1, 0, new Complex(0, 0));
        matrix.setElement(1, 1, posPhase);
        return matrix;
    }
    
    /**
     * Parse a complex matrix string that may contain multi-dimensional arrays
     */
    private Matrix parseComplexMatrix(String matrixStr) throws Exception {
        // Remove outer brackets and split by rows
        matrixStr = matrixStr.trim();
        if (!matrixStr.startsWith("[") || !matrixStr.endsWith("]")) {
            throw new Exception("Matrix must be enclosed in brackets");
        }
        
        matrixStr = matrixStr.substring(1, matrixStr.length() - 1).trim();
        
        // First, try to determine if this is a flat representation or nested
        // Count elements and see if it forms a perfect square for square matrices
        List<String> allElements = parseAllElements(matrixStr);
        int totalElements = allElements.size();
        
        // Check if it's a perfect square (common case for quantum gates)
        int sqrtElements = (int) Math.sqrt(totalElements);
        boolean isPerfectSquare = sqrtElements * sqrtElements == totalElements;
        
        int numRows, numCols;
        
        if (isPerfectSquare && sqrtElements > 1) {
            // Assume it's a square matrix
            numRows = sqrtElements;
            numCols = sqrtElements;
        } else {
            // Try to parse as comma-separated rows
            List<String> rows = parseMatrixRows(matrixStr);
            numRows = rows.size();
            
            if (numRows == 0) {
                throw new Exception("Empty matrix");
            }
            
            // Parse first row to determine column count
            List<String> firstRowElements = parseRowElements(rows.get(0));
            numCols = firstRowElements.size();
            
            // Validate all rows have same number of columns
            for (int i = 1; i < numRows; i++) {
                List<String> rowElements = parseRowElements(rows.get(i));
                if (rowElements.size() != numCols) {
                    throw new Exception("Inconsistent matrix dimensions: row " + i + " has " + rowElements.size() + " elements, expected " + numCols);
                }
            }
        }
        
        // Create matrix and populate with complex numbers
        Matrix matrix = new Matrix(numRows, numCols);
        
        if (isPerfectSquare && sqrtElements > 1) {
            // Fill matrix using flat array interpretation
            for (int i = 0; i < numRows; i++) {
                for (int j = 0; j < numCols; j++) {
                    int elementIndex = i * numCols + j;
                    Complex value = parseComplexNumber(allElements.get(elementIndex).trim());
                    matrix.setElement(i, j, value);
                }
            }
        } else {
            // Fill matrix using row-by-row interpretation
            List<String> rows = parseMatrixRows(matrixStr);
            for (int i = 0; i < numRows; i++) {
                List<String> rowElements = parseRowElements(rows.get(i));
                for (int j = 0; j < numCols; j++) {
                    Complex value = parseComplexNumber(rowElements.get(j).trim());
                    matrix.setElement(i, j, value);
                }
            }
        }
        
        return matrix;
    }
    
    /**
     * Parse all elements from a flat matrix representation
     */
    private List<String> parseAllElements(String matrixContent) {
        List<String> elements = new ArrayList<>();
        
        // Remove all commas and split by spaces for simpler parsing
        String cleanContent = matrixContent.replaceAll(",", " ");
        String[] parts = cleanContent.trim().split("\\s+");
        
        StringBuilder currentElement = new StringBuilder();
        
        for (int i = 0; i < parts.length; i++) {
            String part = parts[i].trim();
            if (part.isEmpty()) continue;
            
            // If this part contains 'i', it's likely the end of a complex number
            if (part.contains("i")) {
                if (currentElement.length() > 0) {
                    // Combine with previous part for complex number like "0.5+0.5i"
                    currentElement.append(part);
                    elements.add(currentElement.toString());
                    currentElement = new StringBuilder();
                } else {
                    // Standalone imaginary number like "i" or "0.5i"
                    elements.add(part);
                }
            } else if (part.startsWith("+") || part.startsWith("-")) {
                if (currentElement.length() > 0) {
                    // This might be the imaginary part of a complex number
                    // Check if the next part has 'i'
                    if (i + 1 < parts.length && parts[i + 1].contains("i")) {
                        currentElement.append(part);
                    } else {
                        // This is a standalone signed number
                        elements.add(currentElement.toString());
                        currentElement = new StringBuilder();
                        elements.add(part);
                    }
                } else {
                    // This is a standalone signed number
                    elements.add(part);
                }
            } else {
                // This is a regular number or the real part of a complex number
                if (currentElement.length() > 0) {
                    // Finish previous element first
                    elements.add(currentElement.toString());
                    currentElement = new StringBuilder();
                }
                
                // Check if next part might be imaginary part
                if (i + 1 < parts.length) {
                    String nextPart = parts[i + 1];
                    if ((nextPart.startsWith("+") || nextPart.startsWith("-")) && 
                        (nextPart.contains("i") || (i + 2 < parts.length && parts[i + 2].contains("i")))) {
                        // This is the real part of a complex number
                        currentElement.append(part);
                    } else {
                        // This is a standalone real number
                        elements.add(part);
                    }
                } else {
                    // Last part, must be standalone
                    elements.add(part);
                }
            }
        }
        
        // Add any remaining element
        if (currentElement.length() > 0) {
            elements.add(currentElement.toString());
        }
        
        return elements;
    }
    
    /**
     * Parse matrix rows, handling nested brackets properly
     */
    private List<String> parseMatrixRows(String matrixContent) {
        List<String> rows = new ArrayList<>();
        
        // Split by comma, but only if not inside brackets
        Pattern rowSplitPattern = Pattern.compile(",(?![^\\[]*\\])");
        String[] rowParts = rowSplitPattern.split(matrixContent);

        for (String rowPart : rowParts) {
            String trimmed = rowPart.trim();
            if (!trimmed.isEmpty()) {
                rows.add(trimmed);
            }
        }
        
        return rows;
    }
    
    /**
     * Parse elements within a row
     */
    private List<String> parseRowElements(String rowContent) {
        List<String> elements = new ArrayList<>();
        
        // Handle space-separated elements with potential complex numbers
        // Split by spaces, but be careful with complex numbers that contain + or -
        String[] parts = rowContent.trim().split("\\s+");
        StringBuilder currentElement = new StringBuilder();
        
        for (int i = 0; i < parts.length; i++) {
            String part = parts[i].trim();
            if (part.isEmpty()) continue;
            
            // If this part contains 'i', it might be part of a complex number
            if (part.contains("i")) {
                // This is likely a complete complex number
                if (currentElement.length() > 0) {
                    // We have a previous part, combine them
                    currentElement.append(part);
                    elements.add(currentElement.toString());
                    currentElement = new StringBuilder();
                } else {
                    // This is a standalone complex number
                    elements.add(part);
                }
            } else if (part.startsWith("+") || part.startsWith("-")) {
                // This might be the imaginary part of a complex number
                if (currentElement.length() > 0) {
                    currentElement.append(part);
                } else {
                    // This is a standalone number starting with + or -
                    elements.add(part);
                }
            } else {
                // Check if this might be the real part of a complex number
                // Look ahead to see if the next part starts with + or - and contains i
                boolean isRealPartOfComplex = false;
                if (i + 1 < parts.length) {
                    String nextPart = parts[i + 1];
                    if ((nextPart.startsWith("+") || nextPart.startsWith("-")) && nextPart.contains("i")) {
                        isRealPartOfComplex = true;
                    }
                }
                
                if (isRealPartOfComplex) {
                    currentElement.append(part);
                } else {
                    // This is a standalone real number
                    if (currentElement.length() > 0) {
                        elements.add(currentElement.toString());
                        currentElement = new StringBuilder();
                    }
                    elements.add(part);
                }
            }
        }
        
        // Add any remaining element
        if (currentElement.length() > 0) {
            elements.add(currentElement.toString());
        }
        
        return elements;
    }
    
    /**
     * Parse a complex number from string (handles both real and complex formats)
     * Now supports mathematical expressions like cos(pi/4), e^(pi/4), etc.
     */
    private Complex parseComplexNumber(String str) throws Exception {
        str = str.trim();
        
        if (str.isEmpty() || str.equals("0")) {
            return new Complex(0, 0);
        }
        
        // First try to evaluate as a mathematical expression
        try {
            return MatrixExpressionEvaluator.evaluateExpression(str);
        } catch (Exception e) {
            // If expression evaluation fails, fall back to original parsing logic
        }
        
        // Handle pure imaginary 'i'
        if (str.equals("i")) {
            return new Complex(0, 1);
        }
        
        // Handle negative imaginary '-i'
        if (str.equals("-i")) {
            return new Complex(0, -1);
        }
        
        // Handle complex numbers in the format "a+bi" or "a-bi"
        if (str.contains("i")) {
            // Find the position of 'i'
            int iPos = str.lastIndexOf('i');
            String withoutI = str.substring(0, iPos) + str.substring(iPos + 1);
            
            double real = 0;
            double imag = 0;
            
            // Look for + or - that separates real and imaginary parts
            int opPos = -1;
            for (int i = 1; i < withoutI.length(); i++) { // Start from 1 to skip leading sign
                if (withoutI.charAt(i) == '+' || withoutI.charAt(i) == '-') {
                    opPos = i;
                    break;
                }
            }
            
            if (opPos > 0) {
                // We have both real and imaginary parts
                String realPart = withoutI.substring(0, opPos).trim();
                String imagPart = withoutI.substring(opPos).trim();
                
                if (!realPart.isEmpty()) {
                    real = Double.parseDouble(realPart);
                }
                
                if (imagPart.equals("+") || imagPart.isEmpty()) {
                    imag = 1;
                } else if (imagPart.equals("-")) {
                    imag = -1;
                } else {
                    imag = Double.parseDouble(imagPart);
                }
            } else {
                // Only imaginary part
                String imagPart = withoutI.trim();
                if (imagPart.isEmpty() || imagPart.equals("+")) {
                    imag = 1;
                } else if (imagPart.equals("-")) {
                    imag = -1;
                } else {
                    imag = Double.parseDouble(imagPart);
                }
            }
            
            return new Complex((float)real, (float)imag);
        } else {
            // Pure real number
            try {
                return new Complex((float)Double.parseDouble(str), 0f);
            } catch (NumberFormatException e) {
                throw new Exception("Invalid number format: " + str);
            }
        }
    }
    
    /**
     * Calculate the total number of qubits needed based on all operations
     */
    private int calculateQubitCount(List<GateOperation> operations) {
        int maxQubit = -1;
 
        for (GateOperation operation : operations) {
            // Prefer parsed numeric indices over raw string scanning to avoid misinterpreting binary labels
            int controlMax = -1;
            int targetMax = -1;
            try {
                int[] cIdx = operation.getControlQubits();
                for (int v : cIdx) controlMax = Math.max(controlMax, v);
                int[] tIdx = operation.getTargetQubits();
                for (int v : tIdx) targetMax = Math.max(targetMax, v);
            } catch (Exception ignore) {
                // Fallback to raw string scanning if needed
                controlMax = Math.max(controlMax, getMaxQubitFromString(operation.getControls()));
                targetMax = Math.max(targetMax, getMaxQubitFromString(operation.getTargetsString()));
            }
            maxQubit = Math.max(maxQubit, Math.max(controlMax, targetMax));
 
            // Include nested conditional/while bodies to ensure enough qubits are allocated
            if (operation instanceof ConditionalOperation) {
                ConditionalOperation co = (ConditionalOperation) operation;
                int nestedMax = calculateMaxQubitInBody(co.getConditionalBody());
                maxQubit = Math.max(maxQubit, nestedMax);
            } else if (operation instanceof WhileOperation) {
                WhileOperation wo = (WhileOperation) operation;
                int nestedMax = calculateMaxQubitInBody(wo.getBodyLines());
                maxQubit = Math.max(maxQubit, nestedMax);
            }
        }
 
        // Return the number of qubits (max index + 1), with minimum of 1
        return Math.max(1, maxQubit + 1);
    }

    // Compute max qubit index used within a nested body (supports nested if/for/while)
    private int calculateMaxQubitInBody(List<String> body) {
        if (body == null) return -1;
        int maxIndex = -1;

        for (int i = 0; i < body.size(); i++) {
            String line = stripInlineComment(body.get(i)).trim();
            if (line.isEmpty() || line.startsWith("#")) continue;

            // Handle macro invocation inside bodies by expanding and recursing for qubit analysis
            Matcher macroInvoke = Pattern.compile("^([A-Za-z_][A-Za-z0-9_]*)\\s*\\[\\s*([^\\]]*)\\s*\\]\\s*$").matcher(line);
            if (macroInvoke.matches()) {
                String name = macroInvoke.group(1).trim();
                if (macros.containsKey(name)) {
                    MacroDefinition def = macros.get(name);
                    String argsStr = macroInvoke.group(2).trim();
                    List<String> actuals = new ArrayList<>();
                    if (!argsStr.isEmpty() && !argsStr.contains("=")) {
                        for (String a : argsStr.split(",")) {
                            String val = a.trim();
                            if (!val.isEmpty()) actuals.add(val);
                        }
                    }
                    if ((argsStr.contains("=") && !def.parameters.isEmpty()) || actuals.size() == def.parameters.size()) {
                        Map<String, String> varMap = new LinkedHashMap<>();
                        if (argsStr.contains("=")) {
                            try {
                                Map<String, String> assigns = parseAssignments(argsStr, -1);
                                for (String param : def.parameters) {
                                    if (assigns.containsKey(param)) varMap.put(param, assigns.get(param));
                                }
                            } catch (Exception ignore) {}
                        } else {
                            for (int ai = 0; ai < def.parameters.size(); ai++) {
                                varMap.put(def.parameters.get(ai), actuals.get(ai));
                            }
                        }
                        List<String> expanded = new ArrayList<>();
                        for (String bodyLine : def.body) {
                            String replaced = substituteParams(bodyLine, varMap);
                            replaced = applyDefinitions(replaced);
                            expanded.add(replaced);
                        }
                        maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(expanded));
                        continue;
                    }
                }
            }

            // WITH block in bodies: just recurse into its body for qubit counting
            Matcher withStart = Pattern.compile("^WITH\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE).matcher(line);
            if (withStart.matches()) {
                List<String> nested = extractNestedBlockFromList(body, i);
                maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(nested));
                i += nested.size() + 1;
                continue;
            }

            // Nested if
            Matcher ifStart = Pattern.compile("^if\\s+(.+?)\\s*:\\s*$").matcher(line);
            if (ifStart.matches()) {
                List<String> nested = extractNestedBlockFromList(body, i);
                maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(nested));
                i += nested.size() + 1; // skip to 'end'
                continue;
            }

            // Nested for (legacy)
            Matcher forStartLegacy = Pattern.compile("^for\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$").matcher(line);
            if (forStartLegacy.matches()) {
                List<String> nested = extractNestedBlockFromList(body, i);
                maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(nested));
                i += nested.size() + 1;
                continue;
            }

            // Nested for (variable-based)
            Matcher forStartVar = Pattern.compile("^for\\s+[A-Za-z_][A-Za-z0-9_]*\\s*\\[\\s*([^\\]]+)\\s*\\]\\s*:\\s*$").matcher(line);
            if (forStartVar.matches()) {
                List<String> nested = extractNestedBlockFromList(body, i);
                maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(nested));
                i += nested.size() + 1;
                continue;
            }

            // Nested while
            Matcher whileStart = Pattern.compile("^while\\s+(.+?)\\s*:\\s*$", Pattern.CASE_INSENSITIVE).matcher(line);
            if (whileStart.matches()) {
                List<String> nested = extractNestedBlockFromList(body, i);
                maxIndex = Math.max(maxIndex, calculateMaxQubitInBody(nested));
                i += nested.size() + 1;
                continue;
            }

            // ORACLE: ORACLE [inputs] [output] [marked_states]
            Matcher oracle = Pattern.compile("^ORACLE\\s+(\\[.*?\\])\\s+(\\[.*?\\])\\s+(?:b?\\[.*?\\])\\s*$").matcher(line);
            if (oracle.matches()) {
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(oracle.group(1).trim()));
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(oracle.group(2).trim()));
                continue;
            }



            // Parametric: NAME(angle) [controls] [targets]
            Matcher param = Pattern.compile("^([A-Za-z]+)\\(([^)]+)\\)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (param.matches()) {
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(param.group(3).trim()));
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(param.group(4).trim()));
                continue;
            }

            // Two brackets: NAME [controls] [targets]
            Matcher op2 = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (op2.matches()) {
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(op2.group(2).trim()));
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(op2.group(3).trim()));
                continue;
            }

            // Single bracket: NAME [targets]
            Matcher one = Pattern.compile("^(.*?)\\s*(\\[.*?\\])\\s*$").matcher(line);
            if (one.matches()) {
                maxIndex = Math.max(maxIndex, getMaxQubitFromString(one.group(2).trim()));
            }
        }
        return maxIndex;
    }

    // Extract nested block lines starting after startIndex until matching 'end', respecting nested structures
    private List<String> extractNestedBlockFromList(List<String> body, int startIndex) {
        List<String> nestedBlock = new ArrayList<>();
        int nestedLevel = 0;
        for (int i = startIndex + 1; i < body.size(); i++) {
            String l = stripInlineComment(body.get(i)).trim();
            if (l.matches("^if\\s+.*:\\s*$") ||
                l.matches("^for\\s*\\[.*\\]\\s*:\\s*$") ||
                l.matches("^for\\s+[A-Za-z_][A-Za-z0-9_]*\\s*\\[.*\\]\\s*:\\s*$") ||
                l.matches("^while\\s+.*:\\s*$") ||
                l.matches("^WITH\\s+.*:\\s*$")) {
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
 
    /**
     * Extract the maximum qubit index from a qubit specification string
     */
    private int getMaxQubitFromString(String qubitStr) {
        if (qubitStr == null || qubitStr.trim().equals("[]")) {
            return -1;
        }
        
        // If this looks like a binary marked-states list, ignore it for qubit counting
        String raw = qubitStr.trim();
        if (raw.startsWith("b[")) {
            return -1;
        }

        // Remove brackets
        String content = qubitStr.replaceAll("[\\[\\]]", "").trim();
        if (content.isEmpty()) {
            return -1;
        }
 
        // Detect equal-length binary strings (e.g., "1110, 0111") which represent states, not qubit indices
        String[] maybeTokens = content.split(",");
        boolean allBinary = true;
        int commonLen = -1;
        for (String t : maybeTokens) {
            String s = t.trim();
            if (!s.matches("[01]+")) { allBinary = false; break; }
            if (commonLen < 0) { commonLen = s.length(); }
            else if (s.length() != commonLen) { allBinary = false; break; }
        }
        if (allBinary && commonLen >= 2) {
            // Treat as binary state labels; do not contribute to qubit index
            return -1;
        }

        int maxIndex = -1;
 
        // Check if the entire content is a single range first
        if (content.startsWith("range(") && content.endsWith(")")) {
            String rangeContent = content.substring(6, content.length() - 1);
 
            // Split on comma for range parts
            String[] rangeParts = rangeContent.split(",");
 
            if (rangeParts.length == 1) {
                // Handle single value like range(n) equivalent to range(0,n-1)
                try {
                    int end = Integer.parseInt(rangeParts[0].trim());
                    maxIndex = Math.max(maxIndex, end - 1);
                } catch (NumberFormatException e) {
                    // Ignore malformed range
                }
            } else if (rangeParts.length == 2) {
                try {
                    int start = Integer.parseInt(rangeParts[0].trim());
                    int end = Integer.parseInt(rangeParts[1].trim());
                    // For range(1,4), we want qubits 1,2,3 (exclude end), so max is end-1
                    maxIndex = Math.max(maxIndex, end - 1);
                } catch (NumberFormatException e) {
                    // Ignore malformed ranges
                }
            }
        } else {
            // Split by comma and process each part
            String[] parts = content.split(",");
            for (String part : parts) {
                part = part.trim();
 
                // Handle individual qubit indices
                try {
                    int index = Integer.parseInt(part);
                    maxIndex = Math.max(maxIndex, index);
                } catch (NumberFormatException e) {
                    // Ignore non-numeric parts
                }
            }
        }
        return maxIndex;
    }
    
    // New: parse iterable values for variable-based for-loops
    private List<String> parseIterableValues(String iterableSpec) throws Exception {
        String spec = iterableSpec.trim();

        // If it's a single identifier, try to resolve from DEFINE and re-parse
        if (spec.matches("[A-Za-z_][A-Za-z0-9_]*") && definitions.containsKey(spec)) {
            spec = definitions.get(spec).trim();
        }

        // Resolve any identifiers/arithmetic within range() to numeric before parsing
        spec = resolveDefinitionValue(spec);

        List<String> values = new ArrayList<>();

        if (spec.startsWith("range(") && spec.endsWith(")")) {
            String inside = spec.substring(6, spec.length() - 1).trim();
            if (inside.isEmpty()) {
                throw new Exception("Empty range() in for-loop iterable");
            }
            String[] parts = inside.split(",");
            int start, end, step;
            if (parts.length == 1) {
                start = 0;
                end = Integer.parseInt(parts[0].trim());
                step = 1;
            } else if (parts.length == 2) {
                start = Integer.parseInt(parts[0].trim());
                end = Integer.parseInt(parts[1].trim());
                step = 1;
            } else if (parts.length == 3) {
                start = Integer.parseInt(parts[0].trim());
                end = Integer.parseInt(parts[1].trim());
                step = Integer.parseInt(parts[2].trim());
                if (step == 0) throw new Exception("range() step cannot be 0");
            } else {
                throw new Exception("Invalid range() arity in for-loop iterable: " + spec);
            }
            if (step > 0) {
                for (int v = start; v < end; v += step) values.add(Integer.toString(v));
            } else {
                for (int v = start; v > end; v += step) values.add(Integer.toString(v));
            }
            return values;
        }

        // Comma-separated list (numbers or expressions). Keep as strings.
        if (spec.contains(",")) {
            String[] parts = spec.split(",");
            for (String p : parts) {
                String val = p.trim();
                if (!val.isEmpty()) values.add(val);
            }
            return values;
        }

        // Single token (number or expression)
        if (!spec.isEmpty()) {
            values.add(spec);
        }

        return values;
    }
    
    /**
     * Parse marked states from a string like "[0,1,5]", "[range(0,4)]", or "b[111,001,010]"
     */
    private List<Integer> parseMarkedStates(String markedStatesStr) throws Exception {
        List<Integer> markedStates = new ArrayList<>();
        
        // Check if this is binary format (starts with 'b')
        boolean isBinaryFormat = markedStatesStr.trim().startsWith("b[");
        
        // Remove brackets and 'b' prefix if present
        String content = markedStatesStr.replaceAll("^\\s*b?", "").replaceAll("[\\[\\]]", "").trim();
        if (content.isEmpty()) {
            return markedStates; // Empty list for no marked states
        }
        
        if (isBinaryFormat) {
            // Parse binary format: b[111,001,010]
            String[] binaryStrings = content.split(",");
            for (String binaryStr : binaryStrings) {
                binaryStr = binaryStr.trim();
                if (binaryStr.isEmpty()) continue;
                
                // Validate binary string (only 0s and 1s)
                if (!binaryStr.matches("[01]+")) {
                    throw new Exception("Invalid binary string in marked states: '" + binaryStr + "'. Only 0s and 1s are allowed.");
                }
                
                try {
                    // Convert binary string to decimal
                    int decimalValue = Integer.parseInt(binaryStr, 2);
                    markedStates.add(decimalValue);
                } catch (NumberFormatException e) {
                    throw new Exception("Failed to parse binary string '" + binaryStr + "' in marked states: " + e.getMessage());
                }
            }
            return markedStates;
        }
        
        // Check if the entire content is a single range
        if (content.startsWith("range(") && content.endsWith(")")) {
            String rangeContent = content.substring(6, content.length() - 1);
            String[] rangeParts = rangeContent.split(",");
            
            if (rangeParts.length == 1) {
                // Handle single value like range(n) equivalent to range(0,n-1)
                try {
                    int end = Integer.parseInt(rangeParts[0].trim());
                    for (int i = 0; i < end; i++) {
                        markedStates.add(i);
                    }
                } catch (NumberFormatException e) {
                    throw new Exception("Invalid range format in marked states: " + content);
                }
            } else if (rangeParts.length == 2) {
                try {
                    int start = Integer.parseInt(rangeParts[0].trim());
                    int end = Integer.parseInt(rangeParts[1].trim());
                    for (int i = start; i < end; i++) {
                        markedStates.add(i);
                    }
                } catch (NumberFormatException e) {
                    throw new Exception("Invalid range format in marked states: " + content);
                }
            }
        } else {
            // Split by comma and process each part
            String[] parts = content.split(",");
            for (String part : parts) {
                part = part.trim();
                
                // Handle range format
                if (part.startsWith("range(") && part.endsWith(")")) {
                    String rangeContent = part.substring(6, part.length() - 1);
                    String[] rangeParts = rangeContent.split(",");
                    
                    if (rangeParts.length == 1) {
                        try {
                            int end = Integer.parseInt(rangeParts[0].trim());
                            for (int i = 0; i < end; i++) {
                                markedStates.add(i);
                            }
                        } catch (NumberFormatException e) {
                            throw new Exception("Invalid range format in marked states: " + part);
                        }
                    } else if (rangeParts.length == 2) {
                        try {
                            int start = Integer.parseInt(rangeParts[0].trim());
                            int end = Integer.parseInt(rangeParts[1].trim());
                            for (int i = start; i < end; i++) {
                                markedStates.add(i);
                            }
                        } catch (NumberFormatException e) {
                            throw new Exception("Invalid range format in marked states: " + part);
                        }
                    }
                } else {
                    // Handle individual state indices
                    try {
                        int state = Integer.parseInt(part);
                        markedStates.add(state);
                    } catch (NumberFormatException e) {
                        throw new Exception("Invalid state index in marked states: " + part);
                    }
                }
            }
        }
        
        return markedStates;
    }
 
    // Holder for MACRO definitions
    private static class MacroDefinition {
        final String name;
        final List<String> parameters;
        final List<String> body;
        final int definedAtLine;

        MacroDefinition(String name, List<String> parameters, List<String> body, int definedAtLine) {
            this.name = name;
            this.parameters = parameters;
            this.body = body;
            this.definedAtLine = definedAtLine;
        }
    }
    

}
