package CLIQ.CLI;

import Engine.Braket;
import Engine.Complex;
import Engine.Gate;
import Engine.Matrix;
import Engine.QuantumMeasurement;
import Engine.QuantumOperations;
// import Engine.QuantumState; // not used
import Engine.QuantumDecoherence;

import Engine.BLASOptimizer;
import Engine.OptimizedShotExecutor;
import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Core.ParameterManager;
import CLIQ.VQE.Hamiltonian.HamiltonianParser;
import CLIQ.VQE.Hamiltonian.QubitCalculator;
import CLIQ.VQE.Utils.AdvancedParameterCounter;
import java.util.Scanner;

import java.io.File;
import java.io.PrintStream;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import java.util.Scanner;
import java.util.Stack;
import java.util.Arrays;
import java.util.ArrayDeque;
import java.util.Deque;
import org.jline.reader.EndOfFileException;
import org.jline.reader.LineReader;
import org.jline.reader.LineReaderBuilder;
import org.jline.reader.impl.history.DefaultHistory;
import org.jline.terminal.Terminal;
import org.jline.terminal.TerminalBuilder;

public class CliqExecutor {
    
    // ==================== INSTANCE VARIABLES ====================
    
    private final Circuit circuit;
    private final String filePath;
    private Braket currentState;
    private int currentStep;
    private final Stack<Braket> history;
    private final Map<Integer, Integer> measurementResults; // Track measurement results
    private final Map<Integer, Integer> whileIterationCounts; // Track iterations for interactive while steps
    private final double depolarizingProb;
    private final double gateFidelity;
    private final double dampingProbability;    // Single probability for amplitude damping per affected qubit per step
    private final double phaseFlipProbability;   // Probability of phase flip (Z error) per gate
    private final double bitFlipProbability;     // Probability of bit flip (X error) per gate
    private final double measurementError;        // Probability of measurement readout error
    private final Random rng;
    private final PrintStream out;
    private final PrintStream err;
    private boolean quietMode = false;          // Suppress intermediate prints when true
    

    
    // Loop control support
    private Deque<LoopContext> loopStack = new ArrayDeque<>();
    
    // ==================== INNER CLASSES ====================
    
    /**
     * Context for managing loop execution state
     */
    private static class LoopContext {
        final int startIndex;
        final int endIndex;
        final String loopType;
        int currentIteration;
        final int maxIterations;
        boolean shouldBreak;
        boolean shouldContinue;
        final Map<String, Object> loopVariables;
        
        LoopContext(int startIndex, int endIndex, String loopType, int maxIterations) {
            this.startIndex = startIndex;
            this.endIndex = endIndex;
            this.loopType = loopType;
            this.currentIteration = 0;
            this.maxIterations = maxIterations;
            this.shouldBreak = false;
            this.shouldContinue = false;
            this.loopVariables = new HashMap<>();
        }
        
        void incrementIteration() {
            currentIteration++;
        }
        
        boolean shouldExit() {
            return shouldBreak || currentIteration >= maxIterations;
        }
        
        boolean shouldSkipToNext() {
            return shouldContinue;
        }
        
        void resetContinueFlag() {
            shouldContinue = false;
        }
    }

    // ==================== CONSTRUCTOR ====================
    
    public CliqExecutor(File cliqFile) throws Exception {
        this(cliqFile, 0.0, 1.0, 0.0, System.out, System.err);
    }

    public CliqExecutor(File cliqFile, double depolarizingProb) throws Exception {
        this(cliqFile, depolarizingProb, 1.0, 0.0, System.out, System.err);
    }

    public CliqExecutor(File cliqFile, double depolarizingProb, double gateFidelity) throws Exception {
        this(cliqFile, depolarizingProb, gateFidelity, 0.0, System.out, System.err);
    }

    public CliqExecutor(File cliqFile, double depolarizingProb, double gateFidelity, double dampingProbability) throws Exception {
        this(cliqFile, depolarizingProb, gateFidelity, dampingProbability, System.out, System.err);
    }

    public CliqExecutor(File cliqFile, PrintStream out, PrintStream err) throws Exception {
        this(cliqFile, 0.0, 1.0, 0.0, out, err);
    }

    public CliqExecutor(File cliqFile, double depolarizingProb, double gateFidelity, double dampingProbability,
                        PrintStream out, PrintStream err) throws Exception {
        CliqParser parser = new CliqParser(cliqFile);
        this.filePath = cliqFile.getAbsolutePath();
        this.circuit = parser.parse();
        this.history = new Stack<>();
        this.measurementResults = new HashMap<>();
        this.whileIterationCounts = new HashMap<>();
        this.out = out;
        this.err = err;
        // Use circuit noise parameters if available, otherwise use provided parameters
        if (circuit.hasNoiseConfiguration()) {
            this.depolarizingProb = circuit.getNoiseDepolarization();
            this.gateFidelity = circuit.getGateFidelity();
            this.dampingProbability = circuit.getDampingProbability();
            this.phaseFlipProbability = circuit.getPhaseFlipProbability();
            this.bitFlipProbability = circuit.getBitFlipProbability();
            this.measurementError = circuit.getMeasurementError();
        } else {
            this.depolarizingProb = Math.max(0.0, Math.min(1.0, depolarizingProb));
            this.gateFidelity = Math.max(0.0, Math.min(1.0, gateFidelity));
            this.dampingProbability = Math.max(0.0, Math.min(1.0, dampingProbability));
            this.phaseFlipProbability = 0.0;
            this.bitFlipProbability = 0.0;
            this.measurementError = 0.0;
        }
        this.rng = new Random(42); // Fixed seed for consistency
        
        reset();
    }

    public CliqExecutor(Circuit circuit) throws Exception {
        this(circuit, null, System.out, System.err);
    }
    
    public CliqExecutor(Circuit circuit, String filePath) throws Exception {
        this(circuit, filePath, System.out, System.err);
    }

    public CliqExecutor(Circuit circuit, String filePath, PrintStream out, PrintStream err) throws Exception {
        this.filePath = filePath;
        this.circuit = circuit;
        this.history = new Stack<>();
        this.measurementResults = new HashMap<>();
        this.whileIterationCounts = new HashMap<>();
        this.out = out;
        this.err = err;
        this.depolarizingProb = circuit.getNoiseDepolarization();
        this.gateFidelity = circuit.getGateFidelity();
        this.dampingProbability = circuit.getDampingProbability();
        this.phaseFlipProbability = circuit.getPhaseFlipProbability();
        this.bitFlipProbability = circuit.getBitFlipProbability();
        this.measurementError = circuit.getMeasurementError();
        this.rng = new Random(42); // Fixed seed for consistency
        
        reset();
    }
    
    
    
    public void startInteractiveSession() {
        try {
            Terminal terminal = TerminalBuilder.builder().system(true).build();
            LineReader reader = LineReaderBuilder.builder()
                    .terminal(terminal)
                    .history(new DefaultHistory())
                    .build();
            String prompt = "\n" + ColorUtils.prompt("cliq> ") + ColorUtils.RESET;
            while (true) {
                String command;
                try {
                    command = reader.readLine(prompt).trim().toLowerCase();
                } catch (IllegalStateException e) {
                    // Scanner closed, exit gracefully
                    break;
                } catch (Exception e) {
                    out.println(ColorUtils.info("\nExiting."));
                    break;
                }

            if (command.isEmpty()) continue;

            // Support: run <shots>
            if (command.startsWith("run ")) {
                String[] parts = command.split("\\s+");
                if (parts.length == 2) {
                    try {
                        int shots = Integer.parseInt(parts[1]);
                        if (shots > 0) {
                            runShots(shots);
                            continue;
                        } else {
                            out.println(ColorUtils.warning("Shots must be a positive integer."));
                            continue;
                        }
                    } catch (NumberFormatException e) {
                        out.println(ColorUtils.warning("Invalid shots number. Usage: run <shots>"));
                        continue;
                    }
                }
            }

            // Support: show <list of qubits>
            if (command.startsWith("show ")) {
                String args = command.substring(5).trim();
                int[] qubits = parseQubitList(args, currentState != null ? currentState.n : circuit.getQubitCount());
                if (qubits == null || qubits.length == 0) {
                    out.println(ColorUtils.info("Usage: show <qubitIndices>. Examples: 'show 0' or 'show 0,2'. Qubit indices are 0-based (leftmost qubit is 0)."));
                } else {
                    printMarginalProbabilities(qubits);
                }
                continue;
            }

            switch (command) {
                case "f":
                case "forward":
                    stepForward();
                    break;
                case "b":
                case "backward":
                    stepBackward();
                    break;
                case "state":
                    printCurrentStepState();
                    break;
                case "r":
                case "reset":
                    reset();
                    out.println(ColorUtils.success("Circuit reset to initial state."));
                    printStateVector();
                    break;
                case "run":
                    runAll();
                    break;
                case "frun":
                    frunAll();
                    break;
                case "rrun":
                    reset();
                    runAll();
                    break;
                case "draw":
                    drawCircuit();
                    break;
                
                case "recompile":
                    recompile();
                    break;
                case "exit":
                case "quit":
                    out.println(ColorUtils.info("Exiting."));
                    return;
                case "help":
                    printHelp();
                    break;
                default:
                    out.println(ColorUtils.warning("Unknown command. Type 'help' for a list of commands."));
            }
            }
        } catch (Exception e) {
            // Check if this is a recompile request and let it bubble up
            if (e instanceof RuntimeException && 
                e.getMessage() != null && 
                e.getMessage().startsWith("RECOMPILE_REQUEST:")) {
                throw (RuntimeException) e; // Re-throw recompile exception
            }
            err.println("Failed to initialize interactive terminal: " + e.getMessage());
            // Fallback to basic scanner
            Scanner scanner = new Scanner(System.in);
            while (true) {
                out.print("\ncliq> ");
                if (!scanner.hasNextLine()) {
                    out.println(ColorUtils.info("\nExiting."));
                    break;
                }
                String command = scanner.nextLine().trim().toLowerCase();
                if (command.isEmpty()) continue;
                if (command.startsWith("run ")) {
                    String[] parts = command.split("\\s+");
                    if (parts.length == 2) {
                        try {
                            int shots = Integer.parseInt(parts[1]);
                            if (shots > 0) {
                                runShots(shots);
                                continue;
                            } else {
                                out.println(ColorUtils.warning("Shots must be a positive integer."));
                                continue;
                            }
                        } catch (NumberFormatException ex) {
                            out.println(ColorUtils.warning("Invalid shots number. Usage: run <shots>"));
                            continue;
                        }
                    }
                }

                // Support: show <list of qubits>
                if (command.startsWith("show ")) {
                    String args = command.substring(5).trim();
                    int[] qubits = parseQubitList(args, currentState != null ? currentState.n : circuit.getQubitCount());
                    if (qubits == null || qubits.length == 0) {
                        out.println(ColorUtils.info("Usage: show <qubitIndices>. Examples: 'show 0' or 'show 0,2'. Qubit indices are 0-based (leftmost qubit is 0)."));
                    } else {
                        printMarginalProbabilities(qubits);
                    }
                    continue;
                }
                switch (command) {
                    case "f":
                    case "forward":
                        stepForward();
                        break;
                    case "b":
                    case "backward":
                        stepBackward();
                        break;
                    case "state":
                        printCurrentStepState();
                        break;
                    case "r":
                    case "reset":
                        reset();
                        out.println(ColorUtils.success("Circuit reset to initial state."));
                        printStateVector();
                        break;
                    case "run":
                        runAll();
                        break;
                    case "frun":
                        frunAll();
                        break;
                    case "rrun":
                        reset();
                        runAll();
                        break;
                    case "draw":
                        drawCircuit();
                        break;
                    
                    case "recompile":
                        recompile();
                        break;
                    case "exit":
                    case "quit":
                        out.println(ColorUtils.info("Exiting."));
                        return;
                    case "help":
                        printHelp();
                        break;
                    default:
                        out.println(ColorUtils.warning("Unknown command. Type 'help' for a list of commands."));
                }
            }
            try { scanner.close(); } catch (Exception ignore) {}
        }
    }

    private void printHelp() {
        out.println(ColorUtils.bold(ColorUtils.cyan("Available commands:")));
        out.println(ColorUtils.info("  forward (f)") + "   - Apply the next gate and show the new state.");
        out.println(ColorUtils.info("  backward (b)") + "  - Revert the last gate and show the previous state.");
        out.println(ColorUtils.info("  reset (r)") + "     - Reset the circuit to its initial |0...0> state.");
        out.println(ColorUtils.info("  state") + "         - Show the current step index and state vector.");
        out.println(ColorUtils.info("  run") + "           - Run all gates from the current step to the end.");
        out.println(ColorUtils.info("  run <shots>") + "   - Run full circuit from start, measure all qubits, show counts.");
        out.println(ColorUtils.info("  show <qubits>") + " - Show marginal probabilities over selected qubits (e.g., 'show 0' or 'show 0,2').");
        out.println(ColorUtils.info("  frun") + "          - Run all gates to final state (no intermediate steps).");
        out.println(ColorUtils.info("  rrun") + "          - Reset, then run all gates from the start.");
        out.println(ColorUtils.info("  recompile") + "     - Reload and restart CLIQ with the same file.");
        out.println(ColorUtils.info("  draw") + "          - Render the circuit as a colored diagram.");
        out.println();
        out.println(ColorUtils.info("  exit / quit") + "   - Exit the application.");
        out.println(ColorUtils.info("  help") + "          - Show this help message.");
    }

    private void printCurrentStepState() {
        int total = circuit.getOperations().size();
        out.println(ColorUtils.info("Current step: ") + ColorUtils.highlight((currentStep + 1) + "/" + total));
        if (currentStep < total) {
            GateOperation next = circuit.getOperations().get(currentStep);
            out.println(ColorUtils.info("Next operation: ") + ColorUtils.gate(next.toString()));
        } else {
            out.println(ColorUtils.warning("At end of circuit."));
        }
        out.println(ColorUtils.cyan("State Vector:"));
        printStateVector();
    }

    private void stepForward() {
        if (currentStep >= circuit.getOperations().size()) {
            out.println(ColorUtils.warning("End of circuit reached."));
            return;
        }

        GateOperation op = circuit.getOperations().get(currentStep);
        
        history.push((Braket) currentState.clone());

        if (!quietMode) {
            out.println(ColorUtils.success("--> Applying Step " + (currentStep + 1) + "/" + circuit.getOperations().size() + ": ") + ColorUtils.gate(op.toString()));
        }

        boolean advanceStep = true;

        if (op.isConditional()) {
            ConditionalOperation conditionalOp = (ConditionalOperation) op;
			try { 
				if (conditionalOp.evaluateCondition(measurementResults)) {
					out.println("Condition met for " + conditionalOp.toString());
                    if (!quietMode) {
                        List<GateOperation> conditionalOperations = conditionalOp.getConditionalOperations(circuit.getCustomMatrices());
                        out.println("  [if] Executing " + conditionalOperations.size() + " operation(s) inside conditional...");
                        for (GateOperation conditionalOpStep : conditionalOperations) {
                            out.println("    [if] -> " + conditionalOpStep.toString());
                            executeOperationExpanded(conditionalOpStep);
                        }
                        // skip the original loop below since we already executed
                    } else {
 					List<GateOperation> conditionalOperations = conditionalOp.getConditionalOperations(circuit.getCustomMatrices());
 					for (GateOperation conditionalOpStep : conditionalOperations) {
 						executeOperationExpanded(conditionalOpStep);
 					}
                    }
				} else {
					out.println("Condition not met for " + conditionalOp.toString());
				}
			} catch (Exception e) {
				err.println("Error evaluating condition: " + e.getMessage());
			}
        } else if (op.isWhile()) {
            WhileOperation whileOp = (WhileOperation) op;
            int iter = whileIterationCounts.getOrDefault(currentStep, 0);
            if (!whileOp.evaluateCondition(measurementResults)) {
                // Exit loop, move to next top-level op
                out.println("While condition false; exiting loop.");
                whileIterationCounts.remove(currentStep);
                advanceStep = true;
            } else if (iter >= whileOp.getMaxIterations()) {
                out.println("While reached max iterations (" + whileOp.getMaxIterations() + "); exiting loop to avoid infinite run.");
                whileIterationCounts.remove(currentStep);
                advanceStep = true;
            } else {
                // Execute a single iteration of the while body without advancing currentStep
                try {
                    if (!quietMode) {
                        out.println("  [while] Iteration " + (iter + 1) + " starting...");
                    }
                    List<GateOperation> bodyOps = whileOp.getBodyOperations(circuit.getCustomMatrices());
                    for (GateOperation bodyOp : bodyOps) {
                        if (!quietMode) {
                            out.println("    [while] -> " + bodyOp.toString());
                        }
                        executeOperationExpanded(bodyOp);
                    }
                } catch (Exception e) {
                    err.println("Error executing while-body: " + e.getMessage());
                }
                whileIterationCounts.put(currentStep, iter + 1);
                advanceStep = false; // stay on this while for next step
            }
        } else if (op.isOracle()) {
            OracleOperation oracleOp = (OracleOperation) op;
            List<GateOperation> cnotGates = oracleOp.generateCNOTGates();
            out.println("Oracle decomposed into " + cnotGates.size() + " CNOT/X gates:");
            
            for (GateOperation cnotGate : cnotGates) {
                out.println("  - Applying: " + cnotGate.getGateName() + " C" + cnotGate.getControls() + " T" + cnotGate.getTargets());
                executeOperationExpanded(cnotGate);
            }
        } else {
            // General gate execution logic
            executeOperationExpanded(op);
        }

        if (advanceStep) {
            currentStep++;
        }

        if (!quietMode) {
            out.println(ColorUtils.cyan("New State Vector:"));
            printStateVector();
        }
    }

    private void stepBackward() {
        if (currentStep <= 0) {
            out.println(ColorUtils.warning("Already at the start of the circuit."));
            return;
        }

        currentStep--;
        GateOperation op = circuit.getOperations().get(currentStep);

        out.println(ColorUtils.yellow("<-- Reverting Step " + (currentStep + 1) + ": ") + ColorUtils.gate(op.toString()));

        if (!history.isEmpty()) {
            currentState = history.pop();
        } else {
            err.println("Error: History is empty, cannot revert state.");
            return;
        }

        out.println(ColorUtils.cyan("Restored State Vector:"));
        printStateVector();
    }

    private void reset() {
        int qubitCount = circuit.getQubitCount();
        this.currentState = new Braket(0, qubitCount); // Initializes to |0...0⟩
        this.currentStep = 0;
        this.history.clear();
        this.measurementResults.clear();
        if (this.whileIterationCounts != null) {
            this.whileIterationCounts.clear();
        }
        
        // Initialize execution manager with current qubit count
        // Execution manager disabled for compilation
    }
    
    /**
     * Execute a single gate operation. This method now correctly handles multi-target gates.
     */
    private void executeGateOperation(GateOperation op) {
        int qubitCount = circuit.getQubitCount();

        if (op.isMeasurement()) {
            for (int targetQubit : op.getTargetQubits()) {
                if (targetQubit >= 0 && targetQubit < qubitCount) {
                    QuantumMeasurement.partialMeasurement(currentState, targetQubit);
                    int measuredValue = determineMeasuredValue(currentState, targetQubit);
                    
                    // Apply measurement error: flip result with probability p
                    if (measurementError > 0.0 && rng.nextDouble() < measurementError) {
                        measuredValue = 1 - measuredValue; // Flip 0↔1
                        if (!quietMode) {
                            out.println(ColorUtils.warning("  [measurement-error] Flipped result for qubit [" + targetQubit + "] (p=" + measurementError + ")"));
                        }
                    }
                    
                    if (!quietMode) {
                        out.println(ColorUtils.measurement("  Measured qubit [" + targetQubit + "] = " + measuredValue));
                    }
                    measurementResults.put(targetQubit, measuredValue);
                }
            }
            return;
        }

        int[] targetQubits = op.getTargetQubits();
        int[] controlQubits = op.getControlQubits();

        // If this is a multi-target custom matrix whose dimension matches 2^(#targets),
        // apply it as a single NxN gate across all targets (with any controls).
        if (targetQubits.length > 1) {
            Matrix maybeCustom = circuit.getCustomMatrices().get(op.getGateName());
            if (maybeCustom != null) {
                int expectedDim = 1 << targetQubits.length;
                if (maybeCustom.n() == expectedDim && maybeCustom.m() == expectedDim) {
                    char[] gateDescrChars = new char[qubitCount];
                    java.util.Arrays.fill(gateDescrChars, '-');
                    for (int controlQubit : controlQubits) {
                        if (controlQubit >= 0 && controlQubit < qubitCount) {
                            gateDescrChars[controlQubit] = '1';
                        }
                    }
                    for (int targetQubit : targetQubits) {
                        if (targetQubit >= 0 && targetQubit < qubitCount) {
                            gateDescrChars[targetQubit] = 'm';
                        }
                    }
                    String gateDescr = new String(gateDescrChars);
                    Gate gate = new Gate(gateDescr, op.getGateName());
                    applyGateWithExecutionManager(gate, targetQubits, controlQubits);
                    // Apply noise models to all affected targets
                    for (int targetQubit : targetQubits) {
                        maybeApplyFidelityNoise(targetQubit, qubitCount);
                        maybeApplyDepolarizingNoise(targetQubit, qubitCount);
                        maybeApplyPhaseFlip(targetQubit, qubitCount);
                        maybeApplyBitFlip(targetQubit, qubitCount);
                        maybeApplyDecoherence(targetQubit);
                    }
                    return;
                }
            }
        }

        // Special case: SWAP gate is a single 2-target operation
        if ("SWAP".equalsIgnoreCase(op.getGateName()) && targetQubits.length == 2) {
            char[] gateDescrChars = new char[qubitCount];
            java.util.Arrays.fill(gateDescrChars, '-');
            for (int controlQubit : controlQubits) {
                gateDescrChars[controlQubit] = '1';
            }
            gateDescrChars[targetQubits[0]] = 'm';
            gateDescrChars[targetQubits[1]] = 'm';
            String gateDescr = new String(gateDescrChars);
            Gate gate = new Gate(gateDescr, op.getGateName());
            applyGateWithExecutionManager(gate, targetQubits, controlQubits);
            // Apply fidelity-induced Pauli noise to both swapped targets
            maybeApplyFidelityNoise(targetQubits[0], qubitCount);
            maybeApplyFidelityNoise(targetQubits[1], qubitCount);
            // Apply depolarizing noise to both swapped targets
            maybeApplyDepolarizingNoise(targetQubits[0], qubitCount);
            maybeApplyDepolarizingNoise(targetQubits[1], qubitCount);
            // Apply phase flip noise to both swapped targets
            maybeApplyPhaseFlip(targetQubits[0], qubitCount);
            maybeApplyPhaseFlip(targetQubits[1], qubitCount);
            // Apply bit flip noise to both swapped targets
            maybeApplyBitFlip(targetQubits[0], qubitCount);
            maybeApplyBitFlip(targetQubits[1], qubitCount);
            // Apply decoherence (amplitude damping) to both swapped targets
            maybeApplyDecoherence(targetQubits[0]);
            maybeApplyDecoherence(targetQubits[1]);
        } else {
            // General case: Apply the gate to each target qubit individually
            for (int targetQubit : targetQubits) {
                if (targetQubit >= 0 && targetQubit < qubitCount) {
                    // out.println("🔧 qubitCount: " + qubitCount + ", targetQubit: " + targetQubit); /* DEBUG: Removed for better UX */
                    char[] individualGateChars = new char[qubitCount];
                    java.util.Arrays.fill(individualGateChars, '-');
                    // out.println("🔧 Array created with length: " + individualGateChars.length); /* DEBUG: Removed for better UX */
                    
                    // Set all controls
                    for (int controlQubit : controlQubits) {
                        if (controlQubit >= 0 && controlQubit < qubitCount) {
                            individualGateChars[controlQubit] = '1';
                        }
                    }
                    
                    // Set this specific target
                    individualGateChars[targetQubit] = 'm';
                    
                    String individualGateDescr = new String(individualGateChars);
                    // out.println("🔧 Creating gate: '" + individualGateDescr + "' (length: " + individualGateDescr.length() + ")"); /* DEBUG: Removed for better UX */
                    Gate gate = new Gate(individualGateDescr, op.getGateName());
                    // out.println("🔧 Gate n: " + gate.n + ", currentState.n: " + currentState.n); /* DEBUG: Removed for better UX */
                    applyGateWithExecutionManager(gate, new int[]{targetQubit}, controlQubits);
                    // Apply fidelity-induced Pauli noise to this target
                    maybeApplyFidelityNoise(targetQubit, qubitCount);
                    // Apply depolarizing noise to this target
                    maybeApplyDepolarizingNoise(targetQubit, qubitCount);
                    // Apply phase flip noise to this target
                    maybeApplyPhaseFlip(targetQubit, qubitCount);
                    // Apply bit flip noise to this target
                    maybeApplyBitFlip(targetQubit, qubitCount);
                    // Apply decoherence (amplitude damping) to this target
                    maybeApplyDecoherence(targetQubit);
                }
            }
        }
    }
    
    /**
     * Apply gate using CPU execution
     */
    private void applyGateWithExecutionManager(Gate gate, int[] targets, int[] controls) {
        // CPU-only execution
        QuantumOperations.implicitApply(gate, currentState, null);
    }
    
    
    
    
    
    
    
    
    
    
    
    
    
    /**
     * Recompile and restart the application with the same file
     */
    private void recompile() {
        if (filePath == null) {
            err.println("❌ Cannot recompile: file path not available");
            return;
        }
        
        // Check if file still exists
        File originalFile = new File(filePath);
        if (!originalFile.exists()) {
            err.println("❌ Cannot recompile: original file no longer exists at " + filePath);
            return;
        }
        
        out.println(ColorUtils.info("🔄 Recompiling and restarting CLIQ..."));
        out.println(ColorUtils.info("📁 File: ") + ColorUtils.highlight(originalFile.getAbsolutePath()));
        
        // Throw special exception to indicate recompile request
        throw new RuntimeException("RECOMPILE_REQUEST:" + originalFile.getAbsolutePath());
    }
    
    
    
    

    public void runAll() {
        out.println(ColorUtils.info("Running from step ") + ColorUtils.highlight((currentStep + 1) + " to end..."));
        while (currentStep < circuit.getOperations().size()) {
            stepForward();
        }
        out.println(ColorUtils.success("Final State Vector:"));
        printStateVector();
    }

    private void frunAll() {
        boolean savedQuiet = quietMode;
        quietMode = true;
        long startNs = System.nanoTime();
        
        // Memory monitoring for large circuits
        Runtime runtime = Runtime.getRuntime();
        long initialMemory = runtime.totalMemory() - runtime.freeMemory();
        long maxMemory = runtime.maxMemory();
        
        if (!quietMode) {
            out.println("🧠 Memory Status:");
            out.println("   Initial: " + (initialMemory / 1024 / 1024) + " MB");
            out.println("   Max: " + (maxMemory / 1024 / 1024) + " MB");
        }
        
        try {
            java.util.List<GateOperation> ops = circuit.getOperations();
            // Enable gate fusion only when noise is effectively disabled
            boolean allowFusion = (depolarizingProb <= 0.0) && (gateFidelity >= 0.999999) && (dampingProbability <= 0.0);
            if (allowFusion) {
                ops = optimizeWithGateFusion(ops, circuit.getQubitCount());
            }
            while (currentStep < ops.size()) {
                GateOperation op = ops.get(currentStep);
                
                // Disable history for large circuits to save memory
                if (circuit.getQubitCount() < 20) {
                    history.push((Braket) currentState.clone());
                }

                if (op.isConditional()) {
                    ConditionalOperation conditionalOp = (ConditionalOperation) op;
                    try { 
                        if (conditionalOp.evaluateCondition(measurementResults)) {
                            List<GateOperation> conditionalOperations = conditionalOp.getConditionalOperations(circuit.getCustomMatrices());
                            for (GateOperation conditionalOpStep : conditionalOperations) {
                                executeOperationExpanded(conditionalOpStep);
                            }
                        }
                    } catch (Exception e) {
                        err.println("Error evaluating condition: " + e.getMessage());
                    }
                } else if (op.isWhile()) {
                    WhileOperation whileOp = (WhileOperation) op;
                    int iter = 0;
                    try {
                        while (whileOp.evaluateCondition(measurementResults) && iter < whileOp.getMaxIterations()) {
                            List<GateOperation> bodyOps = whileOp.getBodyOperations(circuit.getCustomMatrices());
                            for (GateOperation bodyOp : bodyOps) {
                                executeOperationExpanded(bodyOp);
                            }
                            iter++;
                        }
                        if (iter >= whileOp.getMaxIterations() && !quietMode) {
                            out.println("  [while] Max iterations reached (" + whileOp.getMaxIterations() + ") - loop terminated to avoid infinite run.");
                        }
                    } catch (Exception e) {
                        err.println("Error executing while loop: " + e.getMessage());
                    }
                } else if (op.isOracle()) {
                    OracleOperation oracleOp = (OracleOperation) op;
                    List<GateOperation> cnotGates = oracleOp.generateCNOTGates();
                    
                    for (GateOperation cnotGate : cnotGates) {
                        executeOperationExpanded(cnotGate);
                    }
                } else {
                    executeOperationExpanded(op);
                }

                currentStep++;
            }
        } finally {
            long endNs = System.nanoTime();
            double elapsedMs = (endNs - startNs) / 1_000_000.0;
            quietMode = savedQuiet;
            out.println(String.format("Time elapsed: %.3f ms (%.3f s)", elapsedMs, elapsedMs / 1000.0));
        }
    }

    // Simple local fusion of consecutive single-target gates on the same qubit with identical controls
    private java.util.List<GateOperation> optimizeWithGateFusion(java.util.List<GateOperation> ops, int qubitCount) {
        java.util.List<GateOperation> out = new java.util.ArrayList<>();
        int i = 0;
        while (i < ops.size()) {
            GateOperation base = ops.get(i);
            // Only fuse plain gate ops (exclude measurement/oracle/while/conditional/info and multi-target)
            if (base.isMeasurement() || base.isOracle() || base.isWhile() || base.isConditional() || base.isInfo()) {
                out.add(base);
                i++;
                continue;
            }
            int[] baseTargets = base.getTargetQubits();
            int[] baseCtrls = base.getControlQubits();
            if (baseTargets.length != 1) {
                out.add(base);
                i++;
                continue;
            }
            // Start fusion window
            int j = i;
            Engine.Matrix fused = null;
            boolean fusedAny = false;
            while (j < ops.size()) {
                GateOperation g = ops.get(j);
                if (g.isMeasurement() || g.isOracle() || g.isWhile() || g.isConditional() || g.isInfo()) break;
                int[] t = g.getTargetQubits();
                int[] c = g.getControlQubits();
                if (t.length != 1) break;
                if (t[0] != baseTargets[0]) break;
                if (!java.util.Arrays.equals(c, baseCtrls)) break;
                // Obtain 2x2 matrix for this gate; use its parseable string via a temporary Gate
                char[] descrChars = new char[qubitCount];
                java.util.Arrays.fill(descrChars, '-');
                for (int ctrl : baseCtrls) {
                    if (ctrl >= 0 && ctrl < qubitCount) descrChars[ctrl] = '1';
                }
                descrChars[t[0]] = 'm';
                Engine.Gate gate = new Engine.Gate(new String(descrChars), g.getGateName());
                Engine.Matrix m = gate.getMatrix();
                if (m == null || m.n() != 2 || m.m() != 2) break; // stop fusion when not a 2x2
                if (fused == null) {
                    fused = new Engine.Matrix(m); // clone
                } else {
                    // Next applies after previous: total = m * fused
                    fused = m.multiply(fused);
                }
                fusedAny = true;
                j++;
            }
            if (!fusedAny) {
                out.add(base);
                i++;
            } else {
                // Emit a single fused op using a literal matrix expression
                String fusedExpr = fused.toParseableString();
                String controlsStr = toIndexListString(baseCtrls);
                String targetsStr = toIndexListString(baseTargets);
                out.add(new GateOperation(fusedExpr, controlsStr, targetsStr, base.getLineNumber()));
                i = j;
            }
        }
        return java.util.Collections.unmodifiableList(out);
    }

    private String toIndexListString(int[] indices) {
        if (indices == null || indices.length == 0) return "[]";
        StringBuilder sb = new StringBuilder();
        sb.append('[');
        for (int k = 0; k < indices.length; k++) {
            if (k > 0) sb.append(',');
            sb.append(indices[k]);
        }
        sb.append(']');
        return sb.toString();
    }

    private void runShots(int shots) {
        // Check if we should use optimized execution
        if (shouldUseOptimizedExecution(shots)) {
            runOptimizedShots(shots);
        } else {
            runLegacyShots(shots);
        }
    }
    
    /**
     * Determine if optimized execution should be used
     */
    private boolean shouldUseOptimizedExecution(int shots) {
        // Use optimized execution for:
        // - More than 10 shots
        // - Circuits with more than 5 qubits
        // - When parallel processing is beneficial
        // - When parallel processing is beneficial
        // - IMPORTANT: Only for circuits WITHOUT measurements
        return shots > 10 && 
               !circuit.hasMeasurements() &&
               (circuit.getQubitCount() > 5 || 
                Runtime.getRuntime().availableProcessors() > 2);
    }
    
    /**
     * Optimized shot execution using the new framework
     */
    private void runOptimizedShots(int shots) {
        long startTime = System.nanoTime();
        
        // Configure execution based on system capabilities
        OptimizedShotExecutor.Config config = createOptimalConfig();
        OptimizedShotExecutor executor = new OptimizedShotExecutor(config);
        
        try {
            // Execute shots with optimizations
            OptimizedShotExecutor.ShotResult result = executor.executeNoiselessShots(circuit, shots);
            Map<String, Integer> counts = result.getCounts();
            
            // Print results
            printShotResults(counts, shots);
            
            // Performance metrics printing disabled
            // OptimizedShotExecutor.PerformanceMetrics metrics = executor.getPerformanceMetrics();
            // if (metrics != null) {
            //     printPerformanceMetrics(metrics, shots, startTime);
            // }
            
        } finally {
            // Cleanup handled automatically
        }
    }
    
    /**
     * Create optimal execution configuration based on system capabilities
     */
    private OptimizedShotExecutor.Config createOptimalConfig() {
        OptimizedShotExecutor.Config config = new OptimizedShotExecutor.Config();
        

        
        // Adjust based on circuit complexity
        int circuitComplexity = circuit.getOperations().size();
        if (circuitComplexity < 10) {
            config.statePoolSize = 5; // Smaller pool for simple circuits
        } else if (circuitComplexity > 100) {
            config.statePoolSize = 15; // Larger pool for complex circuits
        }
        
        // Adjust based on qubit count
        if (circuit.getQubitCount() > 20) {
            config.statePoolSize = 8; // Reduce pool size for large states
        }
        
        return config;
    }
    
    /**
     * Print shot results in table format
     */
    private void printShotResults(Map<String, Integer> counts, int shots) {
        out.println(ColorUtils.info("Shots: ") + ColorUtils.highlight(String.valueOf(shots)));
        out.println(ColorUtils.info("Qubits: ") + ColorUtils.highlight(String.valueOf(circuit.getQubitCount())));
        out.println(ColorUtils.cyan("Results:"));
        int bitColWidth = Math.max(9, circuit.getQubitCount());
        String headerFmt = String.format("  %%-%ds  %%10s  %%12s", bitColWidth);
        String rowFmt = String.format("  %%-%ds  %%10d  %%12.6f", bitColWidth);
        out.println(String.format(headerFmt, 
            ColorUtils.bold("bitstring"), ColorUtils.bold("count"), ColorUtils.bold("probability")));
        out.println(String.format(headerFmt, "-".repeat(bitColWidth), "-".repeat(10), "-".repeat(12)));
        counts.entrySet().stream()
              .sorted((a,b) -> Integer.compare(b.getValue(), a.getValue()))
              .forEach(e -> {
                  double p = e.getValue() / (double) shots;
                  out.println(String.format(rowFmt, 
                      ColorUtils.quantum(e.getKey()), e.getValue(), p));
              });
    }
    
    /**
     * Print performance metrics for optimized execution
     */
    private void printPerformanceMetrics(OptimizedShotExecutor.PerformanceMetrics metrics, int shots, long startTime) {
        double totalTimeMs = (System.nanoTime() - startTime) / 1_000_000.0;
        out.println();
        out.println("Performance Metrics:");
        out.println("  Total Time: " + String.format("%.2f", totalTimeMs) + "ms");
        out.println("  Avg Time/Shot: " + String.format("%.2f", metrics.getAverageTimePerShot() / 1000.0) + "μs");

        out.println("  Parallel Execution: " + metrics.isParallelExecution());
        out.println("  Optimization: " + (circuit.isStrictlyNoiseless() ? "ENABLED" : "DISABLED (noise detected)"));
    }
    
    /**
     * Legacy shot execution (original implementation)
     */
    private void runLegacyShots(int shots) {
        // Save current interactive state
        Braket savedState = (Braket) currentState.clone();
        int savedStep = currentStep;
        @SuppressWarnings("unchecked")
        Stack<Braket> savedHistory = (Stack<Braket>) history.clone();
        Map<Integer, Integer> savedMeasurements = new HashMap<>(measurementResults);
        boolean savedQuiet = quietMode;

        try {
            quietMode = true; // suppress any prints during gate execution and noise
            int n = circuit.getQubitCount();
            int totalOps = circuit.getOperations().size();

            Map<String, Integer> counts = new HashMap<>();
            QuantumMeasurement qm = new QuantumMeasurement();

            for (int s = 0; s < shots; s++) {
                // Start from |0...0> and step through entire circuit silently
                currentState = new Braket(n); // Use optimized constructor
                currentStep = 0;
                history.clear();
                measurementResults.clear();
                whileIterationCounts.clear();

                while (currentStep < totalOps) {
                    GateOperation op = circuit.getOperations().get(currentStep);
                    if (op.isConditional()) {
                        ConditionalOperation conditionalOp = (ConditionalOperation) op;
                        try {
                            if (conditionalOp.evaluateCondition(measurementResults)) {
                                List<GateOperation> conditionalOperations = conditionalOp.getConditionalOperations(circuit.getCustomMatrices());
                                for (GateOperation conditionalOpStep : conditionalOperations) {
                                    executeOperationExpanded(conditionalOpStep);
                                }
                            }
                        } catch (Exception e) {
                            // ignore errors during shots execution
                        }
                    } else if (op.isWhile()) {
                        WhileOperation whileOp = (WhileOperation) op;
                        int iter = 0;
                        try {
                            while (whileOp.evaluateCondition(measurementResults) && iter < whileOp.getMaxIterations()) {
                                List<GateOperation> bodyOps = whileOp.getBodyOperations(circuit.getCustomMatrices());
                                for (GateOperation bodyOp : bodyOps) {
                                    executeOperationExpanded(bodyOp);
                                }
                                iter++;
                            }
                        } catch (Exception e) {
                            // ignore errors during shots execution
                        }
                    } else if (op.isOracle()) {
                        OracleOperation oracleOp = (OracleOperation) op;
                        List<GateOperation> cnotGates = oracleOp.generateCNOTGates();
                        for (GateOperation cnotGate : cnotGates) {
                            executeOperationExpanded(cnotGate);
                        }
                    } else {
                        executeOperationExpanded(op);
                    }
                    currentStep++;
                }

                // Measure all qubits at end (full measurement)
                Braket observed = (Braket) qm.apply(currentState);
                int index = 0;
                if (observed != null && observed.dimension > 0) {
                    // The constructor Braket(i, n) sets a basis index 'i'. We need to retrieve it.
                    // Recompute by finding non-null element.
                    for (int i = 0; i < observed.dimension; i++) {
                        if (observed.data[i] != null && observed.data[i].magnitudeSquared() > 0.5) { // basis state
                            index = i;
                            break;
                        }
                    }
                }
                String bitString = Integer.toBinaryString(index);
                while (bitString.length() < n) bitString = "0" + bitString;
                counts.put(bitString, counts.getOrDefault(bitString, 0) + 1);
            }

            // Print summary only as a table with probability
            printShotResults(counts, shots);
            
        } finally {
            // Restore state
            quietMode = savedQuiet;
            currentState = savedState;
            currentStep = savedStep;
            history.clear();
            history.addAll(savedHistory);
            measurementResults.clear();
            measurementResults.putAll(savedMeasurements);
        }
    }
    
    // Duplicate method removed

    /**
     * Determine the measured value of a qubit after partial measurement
     * by examining which basis states have non-zero amplitudes
     */
    private int determineMeasuredValue(Braket state, int targetQubit) {
        int n = state.n; // number of qubits
        double prob0 = 0.0; // probability of measuring |0⟩
        double prob1 = 0.0; // probability of measuring |1⟩
        
        for (int i = 0; i < state.dimension; i++) {
            if (state.data[i] != null) {
                double probAmplitude = state.data[i].magnitudeSquared();
                int bitPosition = n - targetQubit - 1;
                boolean qubitIs1 = (i & (1 << bitPosition)) != 0;
                
                if (qubitIs1) {
                    prob1 += probAmplitude;
                } else {
                    prob0 += probAmplitude;
                }
            }
        }
        
        return (prob1 > prob0) ? 1 : 0;
    }
    
    private void printStateVector() {
        StringBuilder sb = new StringBuilder();
        final double THRESHOLD_SQ = 1e-10; // Threshold for squared magnitude

        for (int i = 0; i < currentState.dimension; i++) {
            Complex amplitude = currentState.getElement(i);
            if (amplitude != null && amplitude.magnitudeSquared() > THRESHOLD_SQ) {
                String basisString = Integer.toBinaryString(i);
                while (basisString.length() < currentState.n) {
                    basisString = "0" + basisString;
                }
                double probability = amplitude.magnitudeSquared();
                sb.append(String.format("  " + ColorUtils.quantum("|%s⟩") + " : " + ColorUtils.highlight("%s") + " (" + ColorUtils.info("P = %.6f") + ")\n", 
                    basisString, amplitude.toString(), probability));
            }
        }
        if (sb.length() == 0) {
            out.println(ColorUtils.dim("  (Zero vector)"));
        } else {
            out.print(sb.toString());
        }
    }

    // Print marginal probabilities over the selected qubits (0-based, leftmost qubit is index 0)
    private void printMarginalProbabilities(int[] qubits) {
        if (currentState == null) {
            out.println("No current state available.");
            return;
        }

        int n = currentState.n;
        int k = qubits.length;
        if (k <= 0) {
            out.println("No qubits specified.");
            return;
        }

        int outcomes = 1 << k;
        double[] probs = new double[outcomes];

        for (int i = 0; i < currentState.dimension; i++) {
            Complex amplitude = currentState.getElement(i);
            if (amplitude == null) continue;
            double p = amplitude.magnitudeSquared();
            if (p == 0.0) continue;

            int subIndex = 0;
            for (int j = 0; j < k; j++) {
                int q = qubits[j];
                int bitPos = n - q - 1; // leftmost qubit has index 0
                int bit = (i >> bitPos) & 1;
                subIndex = (subIndex << 1) | bit; // build MSB->LSB following qubits[] order
            }
            probs[subIndex] += p;
        }

        // Normalize small numerical drift
        double sum = 0.0;
        for (double v : probs) sum += v;
        if (sum > 0) {
            for (int idx = 0; idx < outcomes; idx++) probs[idx] /= sum;
        }

        // Print only non-zero probabilities (within epsilon)
        final double PRINT_EPS = 1e-12;
        for (int idx = 0; idx < outcomes; idx++) {
            if (probs[idx] > PRINT_EPS) {
                String bits = Integer.toBinaryString(idx);
                while (bits.length() < k) bits = "0" + bits;
                out.println(String.format(ColorUtils.quantum("|%s>") + " " + ColorUtils.highlight("%.6f"), bits, probs[idx]));
            }
        }
    }

    // Parse a list of qubit indices like "0" or "0,2" or "0 2"; returns empty on error
    private int[] parseQubitList(String arg, int qubitCount) {
        if (arg == null || arg.isEmpty()) return new int[0];
        // Remove surrounding brackets if provided
        String cleaned = arg.trim();
        if ((cleaned.startsWith("[") && cleaned.endsWith("]")) || (cleaned.startsWith("(") && cleaned.endsWith(")"))) {
            cleaned = cleaned.substring(1, cleaned.length() - 1).trim();
        }
        if (cleaned.isEmpty()) return new int[0];

        String[] tokens = cleaned.split("[\\s,]+");
        int[] temp = new int[tokens.length];
        int count = 0;
        for (String t : tokens) {
            if (t.isEmpty()) continue;
            try {
                int q = Integer.parseInt(t);
                if (q < 0 || q >= qubitCount) {
                    out.println("Invalid qubit index: " + q + ". Valid range: 0.." + (qubitCount - 1));
                    return new int[0];
                }
                temp[count++] = q;
            } catch (NumberFormatException e) {
                out.println("Invalid qubit list. Use indices like '0' or '0,2'.");
                return new int[0];
            }
        }
        int[] result = new int[count];
        System.arraycopy(temp, 0, result, 0, count);
        return result;
    }

    // Apply single-qubit depolarizing noise: with probability p apply one of {X,Y,Z} uniformly; otherwise do nothing
    private void maybeApplyDepolarizingNoise(int targetQubit, int qubitCount) {
        if (depolarizingProb <= 0.0) {
            return;
        }
        if (rng.nextDouble() < depolarizingProb) {
            char[] noiseDescrChars = new char[qubitCount];
            Arrays.fill(noiseDescrChars, '-');
            noiseDescrChars[targetQubit] = 'm';
            String descr = new String(noiseDescrChars);
            String[] paulis = {"X", "Y", "Z"};
            String chosen = paulis[rng.nextInt(3)];
            Gate noiseGate = new Gate(descr, chosen);
            QuantumOperations.implicitApply(noiseGate, currentState, null);
            if (!quietMode) {
                out.println("  [noise] Applied depolarizing " + chosen + " on qubit [" + targetQubit + "]");
            }
        }
    }

    // Apply single-qubit Pauli channel derived from average gate fidelity F: p = 2*(1-F)
    private void maybeApplyFidelityNoise(int targetQubit, int qubitCount) {
        if (gateFidelity >= 0.999999) {
            return;
        }
        double p = 2.0 * (1.0 - gateFidelity);
        if (p <= 0.0) {
            return;
        }
        if (p > 1.0) {
            p = 1.0;
        }
        if (rng.nextDouble() < p) {
            char[] noiseDescrChars = new char[qubitCount];
            Arrays.fill(noiseDescrChars, '-');
            noiseDescrChars[targetQubit] = 'm';
            String descr = new String(noiseDescrChars);
            String[] paulis = {"X", "Y", "Z"};
            String chosen = paulis[rng.nextInt(3)];
            Gate noiseGate = new Gate(descr, chosen);
            QuantumOperations.implicitApply(noiseGate, currentState, null);
            if (!quietMode) {
                out.println("  [fidelity] Applied Pauli " + chosen + " on qubit [" + targetQubit + "] (F=" + gateFidelity + ")");
            }
        }
    }

    // Apply amplitude damping-style decoherence to a specific qubit with configured rates
    private void maybeApplyDecoherence(int targetQubit) {
        if (dampingProbability <= 0.0) {
            return;
        }
        double pRemainOne = 1.0 - dampingProbability; // probability that |1> remains |1>
        boolean decayed = QuantumDecoherence.decohere(currentState, pRemainOne, targetQubit);
        if (decayed && !quietMode) {
            out.println("  [decoherence] Applied amplitude damping on qubit [" + targetQubit + "] (p=" + dampingProbability + ")");
        }
    }

    // Apply phase flip noise (Z error) to a specific qubit
    private void maybeApplyPhaseFlip(int targetQubit, int qubitCount) {
        if (phaseFlipProbability <= 0.0) {
            return;
        }
        if (rng.nextDouble() < phaseFlipProbability) {
            char[] noiseDescrChars = new char[qubitCount];
            Arrays.fill(noiseDescrChars, '-');
            noiseDescrChars[targetQubit] = 'm';
            String descr = new String(noiseDescrChars);
            Gate noiseGate = new Gate(descr, "Z");
            QuantumOperations.implicitApply(noiseGate, currentState, null);
            if (!quietMode) {
                out.println("  [phase-flip] Applied Z on qubit [" + targetQubit + "] (p=" + phaseFlipProbability + ")");
            }
        }
    }

    // Apply bit flip noise (X error) to a specific qubit
    private void maybeApplyBitFlip(int targetQubit, int qubitCount) {
        if (bitFlipProbability <= 0.0) {
            return;
        }
        if (rng.nextDouble() < bitFlipProbability) {
            char[] noiseDescrChars = new char[qubitCount];
            Arrays.fill(noiseDescrChars, '-');
            noiseDescrChars[targetQubit] = 'm';
            String descr = new String(noiseDescrChars);
            Gate noiseGate = new Gate(descr, "X");
            QuantumOperations.implicitApply(noiseGate, currentState, null);
            if (!quietMode) {
                out.println("  [bit-flip] Applied X on qubit [" + targetQubit + "] (p=" + bitFlipProbability + ")");
            }
        }
    }

    // Execute an operation with full support for nested structures
    private void executeOperationExpanded(GateOperation op) {
        int qubitCount = circuit.getQubitCount();

        if (op.isConditional()) {
            ConditionalOperation conditionalOp = (ConditionalOperation) op;
            try {
                if (conditionalOp.evaluateCondition(measurementResults)) {
                    List<GateOperation> conditionalOperations = conditionalOp.getConditionalOperations(circuit.getCustomMatrices());
                    if (!quietMode) {
                        out.println("  [if] Executing " + conditionalOperations.size() + " operation(s) inside conditional...");
                    }
                    for (GateOperation child : conditionalOperations) {
                        if (!quietMode) {
                            out.println("    [if] -> " + child.toString());
                        }
                        executeOperationExpanded(child);
                    }
                }
            } catch (Exception e) {
                err.println("Error evaluating condition: " + e.getMessage());
            }
            return;
        }

        if (op.isOracle()) {
            OracleOperation oracleOp = (OracleOperation) op;
            List<GateOperation> cnotGates = oracleOp.generateCNOTGates();
            for (GateOperation cnotGate : cnotGates) {
                executeOperationExpanded(cnotGate);
            }
            return;
        }

        if (op.isInfo()) {
            if (!quietMode) {
                out.println("  " + ((InfoOperation) op).getMessage());
            }
            return;
        }

        if (op.isWhile()) {
            WhileOperation whileOp = (WhileOperation) op;
            int iter = 0;
            try {
                while (whileOp.evaluateCondition(measurementResults) && iter < whileOp.getMaxIterations()) {
                    if (!quietMode) {
                        out.println("  [while] Iteration " + (iter + 1) + " starting...");
                    }
                    List<GateOperation> bodyOps = whileOp.getBodyOperations(circuit.getCustomMatrices());
                    for (GateOperation bodyOp : bodyOps) {
                        if (!quietMode) {
                            out.println("    [while] -> " + bodyOp.toString());
                        }
                        executeOperationExpanded(bodyOp);
                    }
                    iter++;
                }
                if (iter >= whileOp.getMaxIterations() && !quietMode) {
                    out.println("  [while] Max iterations reached (" + whileOp.getMaxIterations() + ") - loop terminated to avoid infinite run.");
                }
                if (!quietMode) {
                    out.println("  [while] Exited after " + iter + " iteration(s).");
                }
            } catch (Exception e) {
                err.println("Error executing while loop: " + e.getMessage());
            }
            return;
        }

        // Handle loop control statements
        if (op.isBreak()) {
            if (!quietMode) {
                out.println("  [break] Breaking out of loop");
            }
            handleBreakStatement();
            return;
        }
        
        if (op.isContinue()) {
            if (!quietMode) {
                out.println("  [continue] Continuing to next iteration");
            }
            handleContinueStatement();
            return;
        }

        // Fallback to plain gate execution (includes measurement and swaps and noise handling)
        if (op.isMeasurement()) {
            for (int targetQubit : op.getTargetQubits()) {
                if (targetQubit >= 0 && targetQubit < qubitCount) {
                    QuantumMeasurement.partialMeasurement(currentState, targetQubit);
                    int measuredValue = determineMeasuredValue(currentState, targetQubit);
                    if (!quietMode) {
                        out.println("  Measured qubit [" + targetQubit + "] = " + measuredValue);
                    }
                    measurementResults.put(targetQubit, measuredValue);
                }
            }
            return;
        }

        // Delegate to gate path
        executeGateOperation(op);
    }

	private static final String ANSI_RESET = "\u001B[0m";
	private static final String ANSI_DIM = "\u001B[2m";
	private static final String ANSI_BOLD = "\u001B[1m";
	private static final String FG_CYAN = "\u001B[36m";
	private static final String FG_BLUE = "\u001B[34m";
	private static final String FG_MAGENTA = "\u001B[35m";
	private static final String FG_YELLOW = "\u001B[33m";
	private static final String FG_GREEN = "\u001B[32m";
	private static final String FG_WHITE = "\u001B[37m";
	private static final String FG_GRAY = "\u001B[90m";

	// Fixed drawing geometry
	private static final int COLUMN_WIDTH = 7;      // visible cells per gate column
	private static final int SEGMENT_START_SPAN = 8; // leading wire span per wrapped segment
	private static final int SEGMENT_END_SPAN = 4;   // trailing wire span per wrapped segment

	// Try to detect terminal width; fall back if unavailable
	private int getTerminalWidthSafe() {
		String cols = System.getenv("COLUMNS");
		if (cols != null) {
			try {
				int w = Integer.parseInt(cols.trim());
				if (w > 0) return w;
			} catch (Exception ignore) { }
		}
		return 100; // sensible default without constructing a terminal
	}

	private java.util.List<StringBuilder> initRows(int qubits) {
		java.util.List<StringBuilder> rows = new java.util.ArrayList<>();
		for (int q = 0; q < qubits; q++) {
			StringBuilder sb = new StringBuilder();
			String label = String.format("q%-2d", q);
			sb.append(ANSI_DIM).append(label).append(ANSI_RESET).append(" ");
			rows.add(sb);
		}
		return rows;
	}

	private void flushRows(java.util.List<StringBuilder> rows) {
		for (StringBuilder sb : rows) {
			out.println(sb.toString());
		}
	}

	private void drawCircuit() {
		int qubits = circuit.getQubitCount();
		if (qubits <= 0) {
			out.println("No qubits to draw.");
			return;
		}
		java.util.List<GateOperation> ops = circuit.getOperations();
		if (ops == null || ops.isEmpty()) {
			out.println("No operations in circuit.");
			return;
		}

		// Determine range: from 0 up to the last applied step (exclusive currentStep)
		int lastIndex = Math.min(Math.max(0, currentStep) - 1, ops.size() - 1);
		boolean hasAny = lastIndex >= 0;

		// Compute available content width (visible cells)
		int termWidth = getTerminalWidthSafe();
		int maxIndexDigits = Math.max(2, Integer.toString(Math.max(0, qubits - 1)).length());
		int labelVisibleWidth = 1 + maxIndexDigits + 1; // 'q' + digits + space
		int contentWidth = Math.max(20, termWidth - labelVisibleWidth);
		int startSpan = Math.min(SEGMENT_START_SPAN, Math.max(0, contentWidth / 6));
		int endSpan = Math.min(SEGMENT_END_SPAN, Math.max(0, contentWidth / 10));
		int maxColumnsPerSegment = Math.max(1, (contentWidth - startSpan - endSpan) / COLUMN_WIDTH);

		java.util.List<StringBuilder> rows = initRows(qubits);
		appendWireSpan(rows, startSpan);
		int columnsUsed = 0;

		Runnable flushSegment = () -> {
			appendWireSpan(rows, endSpan);
			flushRows(rows);
			out.println();
		};

		Runnable startNewSegment = () -> {
			rows.clear();
			rows.addAll(initRows(qubits));
			appendWireSpan(rows, startSpan);
		};

		if (!hasAny) {
			// Nothing applied yet; show baseline only
			appendWireSpan(rows, endSpan);
			flushRows(rows);
		} else {
			for (int i = 0; i <= lastIndex; i++) {
				GateOperation op = ops.get(i);
				if (op.isConditional()) {
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockHeader(rows, "IF"); columnsUsed++;
					try {
						java.util.List<GateOperation> body = ((ConditionalOperation) op).getConditionalOperations(circuit.getCustomMatrices());
						for (GateOperation inner : body) {
							if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
							String label = inner.isMeasurement() ? "M" : inner.getGateName();
							renderGateColumnWithLabel(rows, inner, qubits, label); columnsUsed++;
						}
					} catch (Exception e) {
						if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
						renderPlaceholder(rows, "cond"); columnsUsed++;
					}
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockFooter(rows, "END"); columnsUsed++;
					continue;
				}
				if (op.isWhile()) {
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockHeader(rows, "WH"); columnsUsed++;
					try {
						java.util.List<GateOperation> body = ((WhileOperation) op).getBodyOperations(circuit.getCustomMatrices());
						for (GateOperation inner : body) {
							if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
							String label = inner.isMeasurement() ? "M" : inner.getGateName();
							renderGateColumnWithLabel(rows, inner, qubits, label); columnsUsed++;
						}
					} catch (Exception e) {
						if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
						renderPlaceholder(rows, "while"); columnsUsed++;
					}
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockFooter(rows, "END"); columnsUsed++;
					continue;
				}
				if (op.isOracle()) {
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockHeader(rows, "OR"); columnsUsed++;
					java.util.List<GateOperation> cnot = ((OracleOperation) op).generateCNOTGates();
					if (cnot != null && !cnot.isEmpty()) {
						for (GateOperation g : cnot) {
							if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
							String label = g.isMeasurement() ? "M" : g.getGateName();
							renderGateColumnWithLabel(rows, g, qubits, label); columnsUsed++;
						}
					} else {
						if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
						String label = op.isMeasurement() ? "M" : op.getGateName();
						renderGateColumnWithLabel(rows, op, qubits, label); columnsUsed++;
					}
					if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
					renderBlockFooter(rows, "END"); columnsUsed++;
					continue;
				}
				if (columnsUsed >= maxColumnsPerSegment) { flushSegment.run(); startNewSegment.run(); columnsUsed = 0; }
				String label = op.isMeasurement() ? "M" : op.getGateName();
				renderGateColumnWithLabel(rows, op, qubits, label); columnsUsed++;
			}

			appendWireSpan(rows, endSpan);
			flushRows(rows);
		}
 
		// Legend
		out.println();
		out.println(ANSI_DIM + "Legend:" + ANSI_RESET + " "
				+ FG_BLUE + "●" + ANSI_RESET + " control  "
				+ FG_CYAN + "[G]" + ANSI_RESET + " gate  "
				+ FG_YELLOW + "×" + ANSI_RESET + " swap  "
				+ FG_MAGENTA + "[M]" + ANSI_RESET + " measure  "
				+ FG_GREEN + "OR" + ANSI_RESET + " oracle  "
				+ FG_WHITE + "⊕" + ANSI_RESET + " cnot target");
	}

	private void renderGateColumn(java.util.List<StringBuilder> rows, GateOperation op, int qubits) {
		final int width = COLUMN_WIDTH;
		int[] controls = op.getControlQubits();
		int[] targets = op.getTargetQubits();
		boolean isSwap = "SWAP".equalsIgnoreCase(op.getGateName());
		boolean isMeas = op.isMeasurement();
		boolean isCnotStyle = "X".equalsIgnoreCase(op.getGateName()) && controls.length > 0 && targets.length == 1;

		int minRow = qubits;
		int maxRow = -1;
		for (int c : controls) { minRow = Math.min(minRow, c); maxRow = Math.max(maxRow, c); }
		for (int t : targets) { minRow = Math.min(minRow, t); maxRow = Math.max(maxRow, t); }
		if (minRow > maxRow) {
			appendWireSpan(rows, width);
			return;
		}

		for (int r = 0; r < rows.size(); r++) {
			StringBuilder sb = rows.get(r);
			// build baseline
			StringBuilder seg = new StringBuilder();
			for (int i = 0; i < width; i++) seg.append('─');
			// vertical linkage through affected span
			if (r >= minRow && r <= maxRow) {
				seg.setCharAt(width / 2, '│');
			}

			// controls
			if (contains(controls, r)) {
				int mid = width / 2;
				String dot = FG_BLUE + "●" + ANSI_RESET;
				// Place control dot, ensuring it overwrites the vertical line
				seg.setCharAt(mid, ' '); // Clear the position first
				replaceSpan(seg, mid, 1, dot, width);
			}

			// targets
			if (contains(targets, r)) {
				int mid = width / 2;
				if (isSwap && targets.length == 2) {
					String cross = FG_YELLOW + "×" + ANSI_RESET;
					replaceAt(seg, mid, cross);
				} else if (isCnotStyle) {
					String plus = FG_WHITE + "⊕" + ANSI_RESET;
					replaceAt(seg, mid, plus);
				} else if (isMeas) {
					String label = FG_MAGENTA + "[M]" + ANSI_RESET;
					replaceSpan(seg, mid - 1, 3, label, width);
				} else {
					String name = normalizeGateName(op.getGateName());
					String label = FG_CYAN + "[" + name + "]" + ANSI_RESET;
					int labW = Math.min(3, name.length());
					int start = mid - 2; // room for [x]
					replaceSpan(seg, start, 3 + 2, label, width);
				}
			}

			sb.append(seg);
		}
	}

	private void renderBlockHeader(java.util.List<StringBuilder> rows, String tag) {
		final int width = COLUMN_WIDTH;
		for (int r = 0; r < rows.size(); r++) {
			StringBuilder seg = new StringBuilder();
			for (int i = 0; i < width; i++) seg.append('─');
			int mid = width / 2;
			String label = FG_GREEN + ANSI_BOLD + tag + ANSI_RESET;
			replaceSpan(seg, mid - Math.min(2, tag.length()/2), Math.min(3, tag.length()), label, width);
			rows.get(r).append(seg);
		}
	}

	private void renderBlockFooter(java.util.List<StringBuilder> rows, String tag) {
		final int width = COLUMN_WIDTH;
		for (int r = 0; r < rows.size(); r++) {
			StringBuilder seg = new StringBuilder();
			for (int i = 0; i < width; i++) seg.append('─');
			int mid = width / 2;
			String label = FG_GRAY + tag + ANSI_RESET;
			replaceSpan(seg, mid - Math.min(2, tag.length()/2), Math.min(3, tag.length()), label, width);
			rows.get(r).append(seg);
		}
	}

	private void renderPlaceholder(java.util.List<StringBuilder> rows, String tag) {
		final int width = COLUMN_WIDTH;
		for (int r = 0; r < rows.size(); r++) {
			StringBuilder seg = new StringBuilder();
			for (int i = 0; i < width; i++) seg.append('─');
			int mid = width / 2;
			String label = FG_GRAY + tag + ANSI_RESET;
			replaceSpan(seg, mid - Math.min(2, tag.length()/2), Math.min(3, tag.length()), label, width);
			rows.get(r).append(seg);
		}
	}

	private void appendWireSpan(java.util.List<StringBuilder> rows, int width) {
		for (StringBuilder sb : rows) {
			for (int i = 0; i < width; i++) sb.append('─');
		}
	}

	private boolean contains(int[] arr, int v) {
		for (int x : arr) if (x == v) return true;
		return false;
	}

	private void replaceAt(StringBuilder seg, int pos, String token) {
		// Replace a single char slot with a token by inserting and trimming segment to fixed width
		seg.deleteCharAt(pos);
		seg.insert(pos, token);
	}

	private void replaceSpan(StringBuilder seg, int start, int span, String token, int width) {
		int s = Math.max(0, start);
		int e = Math.min(Math.max(seg.length(), width), start + span);
		if (s < 0) s = 0;
		if (e > seg.length()) e = seg.length();
		if (s > e) s = Math.max(0, Math.min(s, seg.length()));
		// Remove the span so we don't leave padding that shows as gaps
		if (s < e) seg.delete(s, e);
		seg.insert(s, token);
	}

	private String normalizeGateName(String name) {
		if (name == null || name.isEmpty()) return "?";
		String base = name;
		// Remove parameters like RX(10.0) or Ph(pi/8)
		int paren = base.indexOf('(');
		if (paren > 0) base = base.substring(0, paren);
		// Remove any suffix after underscore (e.g., RX_conditional)
		int us = base.indexOf('_');
		if (us > 0) base = base.substring(0, us);
		// Strip trailing digits (e.g., RZ10 -> RZ)
		int end = base.length();
		while (end > 0 && Character.isDigit(base.charAt(end - 1))) end--;
		base = base.substring(0, end);
		base = base.trim().toUpperCase();
		// Normalize known prefixes
		if (base.startsWith("RPH")) base = "RPh";
		else if (base.startsWith("PH")) base = "Ph";
		else if (base.startsWith("RX")) base = "Rx";
		else if (base.startsWith("RY")) base = "Ry";
		else if (base.startsWith("RZ")) base = "Rz";
		else if (base.startsWith("RH")) base = "Rh";
		// Trim to at most 3 characters for compact box
		if (base.length() > 3) base = base.substring(0, 3);
		if (base.isEmpty()) return "?";
		return base;
	}

	private void renderGateColumnWithLabel(java.util.List<StringBuilder> rows, GateOperation op, int qubits, String fullLabel) {
		int[] controls = op.getControlQubits();
		int[] targets = op.getTargetQubits();
		boolean isSwap = "SWAP".equalsIgnoreCase(op.getGateName());
		boolean isMeas = op.isMeasurement();
		boolean isCnotStyle = "X".equalsIgnoreCase(op.getGateName()) && controls.length > 0 && targets.length == 1;

		int minRow = qubits;
		int maxRow = -1;
		for (int c : controls) { minRow = Math.min(minRow, c); maxRow = Math.max(maxRow, c); }
		for (int t : targets) { minRow = Math.min(minRow, t); maxRow = Math.max(maxRow, t); }
		if (minRow > maxRow) {
			appendWireSpan(rows, COLUMN_WIDTH);
			return;
		}

		String labelText = isMeas ? "[M]" : ("[" + (fullLabel == null ? normalizeGateName(op.getGateName()) : fullLabel) + "]");
		int width = Math.max(COLUMN_WIDTH, labelText.length() + 2);

		for (int r = 0; r < rows.size(); r++) {
			StringBuilder sb = rows.get(r);
			StringBuilder seg = new StringBuilder();
			for (int i = 0; i < width; i++) seg.append('─');
			if (r >= minRow && r <= maxRow) {
				seg.setCharAt(Math.min(width - 1, width / 2), '│');
			}

			if (contains(controls, r)) {
				int mid = width / 2;
				String dot = FG_BLUE + "●" + ANSI_RESET;
				// Place control dot, ensuring it overwrites the vertical line
				seg.setCharAt(mid, ' '); // Clear the position first
				replaceSpan(seg, mid, 1, dot, width);
			}

			if (contains(targets, r)) {
				int mid = width / 2;
				if (isSwap && targets.length == 2) {
					String cross = FG_YELLOW + "×" + ANSI_RESET;
					replaceAt(seg, mid, cross);
				} else if (isCnotStyle) {
					String plus = FG_WHITE + "⊕" + ANSI_RESET;
					replaceAt(seg, mid, plus);
				} else {
					String colored = FG_CYAN + labelText + ANSI_RESET;
					int start = Math.max(0, mid - Math.min(mid, colored.length() / 2));
					replaceSpan(seg, start, Math.min(width - start, colored.length()), colored, width);
				}
			}

			sb.append(seg);
		}
	}
	
	/**
	 * Handle break statement in loops
	 */
	private void handleBreakStatement() {
		if (loopStack.isEmpty()) {
			err.println("⚠️  Break statement outside of loop - ignoring");
			return;
		}
		
		LoopContext currentLoop = loopStack.peek();
		currentLoop.shouldBreak = true;
		
		// Skip to the end of the current loop
		currentStep = currentLoop.endIndex;
	}
	
	/**
	 * Handle continue statement in loops
	 */
	private void handleContinueStatement() {
		if (loopStack.isEmpty()) {
			err.println("⚠️  Continue statement outside of loop - ignoring");
			return;
		}
		
		LoopContext currentLoop = loopStack.peek();
		currentLoop.shouldContinue = true;
		
		// Skip to the next iteration by moving to end of current iteration
		// The loop execution logic will handle jumping to the next iteration
	}
	
	/**
	 * Enter a new loop context
	 */
	private void enterLoop(String loopType, int startIndex, int endIndex, int maxIterations) {
		LoopContext context = new LoopContext(startIndex, endIndex, loopType, maxIterations);
		loopStack.push(context);
		
		if (!quietMode) {
			out.println("  [" + loopType + "] Starting loop at step " + startIndex + 
							   ", max iterations: " + maxIterations);
		}
	}
	
	/**
	 * Exit the current loop context
	 */
	private void exitLoop() {
		if (loopStack.isEmpty()) {
			return;
		}
		
		LoopContext completedLoop = loopStack.pop();
		
		if (!quietMode) {
			out.println("  [" + completedLoop.loopType + "] Completed loop after " + 
							   completedLoop.currentIteration + " iterations");
		}
	}
	
	/**
	 * Check if we should continue the current loop
	 */
	private boolean shouldContinueLoop() {
		if (loopStack.isEmpty()) {
			return false;
		}
		
		LoopContext currentLoop = loopStack.peek();
		
		// Handle break statement
		if (currentLoop.shouldBreak) {
			exitLoop();
			return false;
		}
		
		// Handle continue statement
		if (currentLoop.shouldContinue) {
			currentLoop.resetContinueFlag();
			currentLoop.incrementIteration();
			
			// Jump back to the start of the loop
			currentStep = currentLoop.startIndex;
			return true;
		}
		
		// Normal iteration check
		if (currentLoop.currentIteration >= currentLoop.maxIterations) {
			exitLoop();
			return false;
		}
		
		currentLoop.incrementIteration();
		currentStep = currentLoop.startIndex;
		return true;
	}
	
	/**
	 * Get current loop iteration count
	 */
	private int getCurrentLoopIteration() {
		if (loopStack.isEmpty()) {
			return 0;
		}
		
		return loopStack.peek().currentIteration;
	}
	
	/**
	 * Check if we're inside a loop
	 */
	private boolean isInLoop() {
		return !loopStack.isEmpty();
	}

	/**
	 * Handles VQE command - interactive VQE optimization
	 */
	public void runVQESession() {
		Scanner scanner = new Scanner(System.in);
		
		try {
			out.println(ColorUtils.cyan("=== VQE Mode ==="));
			
			// Analyze current circuit for VQE compatibility
			VQECircuitAnalysis analysis = analyzeCircuitForVQE();
			
			if (!analysis.isValid) {
				out.println(ColorUtils.error("❌ " + analysis.errorMessage));
				return;
			}
			
			// Display circuit information
			out.println(ColorUtils.info("Circuit Analysis:"));
			out.println("  Number of qubits: " + ColorUtils.highlight(String.valueOf(analysis.numQubits)));
			out.println("  Number of parameters (@): " + ColorUtils.highlight(String.valueOf(analysis.numParameters)));
			
			// Show parameter breakdown if available
			if (analysis.parameterBreakdown != null && !analysis.parameterBreakdown.isEmpty()) {
				out.println(ColorUtils.info("  Parameter breakdown:"));
				for (Map.Entry<String, Integer> entry : analysis.parameterBreakdown.entrySet()) {
					out.println("    " + entry.getKey() + ": " + ColorUtils.highlight(String.valueOf(entry.getValue())));
				}
			}
			
			// Show warnings if any
			if (analysis.parameterWarnings != null && !analysis.parameterWarnings.isEmpty()) {
				out.println(ColorUtils.warning("  Parameter counting warnings:"));
				for (String warning : analysis.parameterWarnings) {
					out.println("    " + ColorUtils.warning("⚠️  " + warning));
				}
			}
			
			out.println("  Measurements found: " + (analysis.hasMeasurements ? ColorUtils.warning("⚠️  Yes (VQE warning)") : ColorUtils.success("✓ No")));
			
			// Get user input
			out.println();
			String hamiltonian = promptForInput(scanner, "Enter Hamiltonian (e.g., \"Z0 Z1 + 0.5*X0 X1\"):");
			String iterationsStr = promptForInput(scanner, "Number of iterations:");
			String shotsStr = promptForInput(scanner, "Number of shots:");
			String outputFile = promptForInput(scanner, "Output JSON file:");
			
			// Validate and parse inputs
			int iterations = parseIntInput(iterationsStr, "iterations", 1, 10000);
			int shots = parseIntInput(shotsStr, "shots", 1, 100000);
			
			if (iterations == -1 || shots == -1) {
				return; // Invalid input
			}
			
            // Execute VQE
            out.println(ColorUtils.info("\n🚀 Starting VQE optimization..."));
            executeVQE(hamiltonian, analysis.circuitTemplate, iterations, shots, outputFile);
			
		} catch (Exception e) {
			err.println(ColorUtils.error("VQE command failed: " + e.getMessage()));
		} finally {
			scanner.close();
		}
	}
	
	/**
	 * Analyzes current circuit for VQE compatibility
	 */
	private VQECircuitAnalysis analyzeCircuitForVQE() {
		VQECircuitAnalysis analysis = new VQECircuitAnalysis();
		
		try {
			// Count qubits
			analysis.numQubits = circuit.getQubitCount();
			
			// Extract circuit template
			StringBuilder circuitBuilder = new StringBuilder();
			for (GateOperation operation : circuit.getOperations()) {
				if (operation instanceof InfoOperation) {
					continue; // Skip info operations
				}
				circuitBuilder.append(operation.toRawString()).append("\n");
				
				// Check for measurements
				if (operation.isMeasurement()) {
					analysis.hasMeasurements = true;
				}
			}
			
			analysis.circuitTemplate = circuitBuilder.toString().trim();
			
			// Count parameters using advanced parameter counting system
			AdvancedParameterCounter.ParameterCountResult paramResult = 
				AdvancedParameterCounter.countParameters(analysis.circuitTemplate);
			analysis.numParameters = paramResult.getTotalParameters();
			analysis.parameterBreakdown = paramResult.getBreakdown();
			analysis.parameterWarnings = paramResult.getWarnings();
			
			// Validate
			analysis.isValid = true;
			if (analysis.numParameters == 0) {
				analysis.isValid = false;
				analysis.errorMessage = "No parameters found. Use gates with @ markers like Rx(@), Ry(@), Rz(@), Ph(@)";
			}
			// Note: Measurements are allowed but VQE will handle them appropriately
			// The warning is displayed in the command interface
			
		} catch (Exception e) {
			analysis.isValid = false;
			analysis.errorMessage = "Circuit analysis failed: " + e.getMessage();
		}
		
		return analysis;
	}
	
	/**
	 * Counts @ parameters in circuit template including complex structures
	 */
	private int countParametersInCircuit(String circuitTemplate) {
		int count = 0;
		String[] lines = circuitTemplate.split("\n");
		
		for (String line : lines) {
			line = line.trim();
			
			// Skip comments and empty lines
			if (line.isEmpty() || line.startsWith("#")) {
				continue;
			}
			
			// Count @ in rotation and phase gates (case insensitive)
			if (line.matches("(?i).*(RX|RY|RZ|PH|RPH).*\\(.*@.*\\).*")) {
				// Count all @ occurrences in this line
				int atIndex = line.indexOf('@');
				while (atIndex != -1) {
					count++;
					atIndex = line.indexOf('@', atIndex + 1);
				}
			}
			
			// Also check for parametric gates in macro definitions and loops
			// These will be expanded during execution, so we count them now
			if (line.toLowerCase().startsWith("macro ") || line.toLowerCase().startsWith("for ") || 
				line.toLowerCase().startsWith("while ") || line.toLowerCase().startsWith("if ")) {
				// Count @ in the body of control structures
				// This is a simplified approach - in practice, you'd need to parse the full structure
				int atIndex = line.indexOf('@');
				while (atIndex != -1) {
					count++;
					atIndex = line.indexOf('@', atIndex + 1);
				}
			}
		}
		
		return count;
	}
	
	/**
	 * Prompts user for input with validation
	 */
	private String promptForInput(Scanner scanner, String prompt) {
		out.println(ColorUtils.prompt(prompt));
		out.print(ColorUtils.prompt("> "));
		return scanner.nextLine().trim();
	}
	
	/**
	 * Parses and validates integer input
	 */
	private int parseIntInput(String input, String fieldName, int min, int max) {
		try {
			int value = Integer.parseInt(input);
			if (value < min || value > max) {
				out.println(ColorUtils.warning("⚠️  " + fieldName + " must be between " + min + " and " + max));
				return -1;
			}
			return value;
		} catch (NumberFormatException e) {
			out.println(ColorUtils.warning("⚠️  Invalid " + fieldName + ". Please enter a valid integer."));
			return -1;
		}
	}
	
	/**
	 * Executes VQE optimization with given parameters
	 */
	private void executeVQE(String hamiltonian, String circuitTemplate, 
			int iterations, int shots, String outputFile) {
		
		try {
			// Create VQE executor with quiet mode enabled (CPU-only)
			VQEExecutor vqeExecutor = new VQEExecutor(hamiltonian, circuitTemplate, false, outputFile, true);
			
			// Execute optimization
			VQEExecutor.VQEResults results = vqeExecutor.execute();
			
			if (results == null) {
				out.println(ColorUtils.error("❌ VQE execution failed"));
				return;
			}
			
			// Display final summary results only
			out.println(ColorUtils.success("\n=== VQE Final Results ==="));
			out.println(ColorUtils.info("Optimized Energy: ") + ColorUtils.highlight(String.format("%.8f", results.getOptimizedEnergy())));
			if (!Double.isNaN(results.getAnalyticalEnergy())) {
				out.println(ColorUtils.info("Analytical Energy: ") + ColorUtils.highlight(String.format("%.8f", results.getAnalyticalEnergy())));
				out.println(ColorUtils.info("Absolute Error: ") + ColorUtils.highlight(String.format("%.2e", results.getError())));
				out.println(ColorUtils.info("Relative Error: ") + ColorUtils.highlight(String.format("%.6f%%", results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100)));
			}
			out.println(ColorUtils.info("Execution Time: ") + ColorUtils.highlight(String.valueOf(results.getExecutionTime()) + " ms"));
			out.println(ColorUtils.info("Results saved to: ") + ColorUtils.highlight(outputFile));
			out.println(ColorUtils.success("========================"));
			
			// Note: Removed System.exit(0) to prevent program from exiting
			
		} catch (Exception e) {
			err.println(ColorUtils.error("VQE execution error: " + e.getMessage()));
		}
	}
	
    /**
     * Executes shots for VQE measurement and returns counts
     */
    public java.util.Map<String, Integer> executeShotsForVQE(int shots) {
        // Save current state
        Braket savedState = (Braket) currentState.clone();
        int savedStep = currentStep;
        @SuppressWarnings("unchecked")
        java.util.Stack<Braket> savedHistory = (java.util.Stack<Braket>) history.clone();
        java.util.Map<Integer, Integer> savedMeasurements = new java.util.HashMap<>(measurementResults);
        boolean savedQuiet = quietMode;
        
        java.util.Map<String, Integer> counts = new java.util.HashMap<>();
        
        try {
            quietMode = true; // Suppress output during VQE execution
            
            for (int shot = 0; shot < shots; shot++) {
                // Reset to initial state for each shot
                reset();
                
                // Execute all operations
                while (currentStep < circuit.getOperations().size()) {
                    stepForward();
                }
                
                // Measure all qubits in computational basis
                StringBuilder bitString = new StringBuilder();
                for (int qubit = 0; qubit < circuit.getQubitCount(); qubit++) {
                    // Measure qubit and get result
                    QuantumMeasurement.partialMeasurement(currentState, qubit);
                    int measuredValue = determineMeasuredValue(currentState, qubit);
                    bitString.append(measuredValue);
                }
                
                String result = bitString.toString();
                counts.put(result, counts.getOrDefault(result, 0) + 1);
            }
            
        } finally {
            // Restore state
            quietMode = savedQuiet;
            currentState = savedState;
            currentStep = savedStep;
            history.clear();
            history.addAll(savedHistory);
            measurementResults.clear();
            measurementResults.putAll(savedMeasurements);
        }
        
        return counts;
    }
    
    /**
     * Container for VQE circuit analysis results
     */
    private static class VQECircuitAnalysis {
        boolean isValid = true;
        String errorMessage = "";
        int numQubits = 0;
        int numParameters = 0;
        boolean hasMeasurements = false;
        String circuitTemplate = "";
        Map<String, Integer> parameterBreakdown;
        List<String> parameterWarnings;
	}
	
	/**
	 * Clean up resources
	 */
	public void cleanup() {
		// CPU-only execution - no special cleanup needed
		
		// Clear loop stack
		loopStack.clear();
		
		out.println("🧹 CLIQ Executor cleaned up");
	}
}
