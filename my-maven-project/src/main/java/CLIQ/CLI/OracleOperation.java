package CLIQ.CLI;

import Engine.Matrix;
import Engine.Complex;
import java.util.List;
import java.util.ArrayList;
import java.util.Map;

public class OracleOperation extends GateOperation {
    private final String inputQubits;
    private final String outputQubit;
    private final List<Integer> markedStates;
    
    public OracleOperation(String inputQubits, String outputQubit, List<Integer> markedStates, int lineNumber) {
        super("ORACLE", "[]", inputQubits + "," + outputQubit, lineNumber);
        this.inputQubits = inputQubits;
        this.outputQubit = outputQubit;
        this.markedStates = new ArrayList<>(markedStates);
    }
    
    public String getInputQubits() {
        return inputQubits;
    }
    
    public String getOutputQubit() {
        return outputQubit;
    }
    
    public List<Integer> getMarkedStates() {
        return new ArrayList<>(markedStates);
    }
    
    /**
     * Generate the oracle matrix based on input qubits and marked states
     */
    public Matrix generateOracleMatrix(Map<String, Matrix> customMatrices) {
        // Parse input qubits to get the number of inputs
        int[] inputQubitIndices = parseAllQubitIndices(inputQubits);
        int numInputQubits = inputQubitIndices.length;
        
        // Parse output qubit
        int[] outputQubitIndices = parseAllQubitIndices(outputQubit);
        if (outputQubitIndices.length != 1) {
            throw new IllegalArgumentException("Oracle must have exactly one output qubit");
        }
        
        // Total qubits involved (inputs + output)
        int totalQubits = numInputQubits + 1;
        int matrixSize = 1 << totalQubits; // 2^totalQubits
        
        // Create identity matrix
        Matrix oracleMatrix = new Matrix(matrixSize, matrixSize);
        for (int i = 0; i < matrixSize; i++) {
            for (int j = 0; j < matrixSize; j++) {
                if (i == j) {
                    oracleMatrix.setElement(i, j, new Complex(1, 0));
                } else {
                    oracleMatrix.setElement(i, j, new Complex(0, 0));
                }
            }
        }
        
        // Apply oracle marking: for each marked state, flip the output qubit
        for (Integer markedState : markedStates) {
            if (markedState >= 0 && markedState < (1 << numInputQubits)) {
                // For each input state combination
                for (int outputState = 0; outputState < 2; outputState++) {
                    // Calculate the full state index: input state + output state
                    int fullStateIndex = (markedState << 1) | outputState;
                    int flippedOutputState = 1 - outputState;
                    int targetStateIndex = (markedState << 1) | flippedOutputState;
                    
                    // Swap the matrix elements to create the oracle behavior
                    Complex temp = oracleMatrix.getElement(fullStateIndex, fullStateIndex);
                    oracleMatrix.setElement(fullStateIndex, fullStateIndex, 
                                          oracleMatrix.getElement(targetStateIndex, targetStateIndex));
                    oracleMatrix.setElement(targetStateIndex, targetStateIndex, temp);
                }
            }
        }
        
        return oracleMatrix;
    }
    
    /**
     * Generate CNOT gates using the DrawBooleanFunction approach
     * This returns a list of gate operations that implement the oracle
     */
    public List<GateOperation> generateCNOTGates() {
        try {
            // Parse input qubits to get the number of inputs
            int[] inputQubitIndices = parseAllQubitIndices(inputQubits);
            int numInputQubits = inputQubitIndices.length;
            
            // Parse output qubit
            int[] outputQubitIndices = parseAllQubitIndices(outputQubit);
            if (outputQubitIndices.length != 1) {
                throw new IllegalArgumentException("Oracle must have exactly one output qubit");
            }
            int targetQubit = outputQubitIndices[0];
            
            // Use the boolean function approach to generate the oracle
            java.util.Vector<Integer> markedStatesVector = new java.util.Vector<>(markedStates);
            
            // Create BooleanExpr to convert marked states to Reed-Muller form
            Engine.OracleBooleanExpression booleanExpr = new Engine.OracleBooleanExpression(numInputQubits, markedStatesVector);
            
            String reedMullerExpr = booleanExpr.getExpr();
            boolean negateOutput = booleanExpr.isNegated();
            
            
            List<GateOperation> cnotGates = new ArrayList<>();
            
            // Generate CNOT gates based on Reed-Muller expression
            if (!reedMullerExpr.isEmpty()) {
                // Split by XOR (^) to get individual terms
                String[] terms = reedMullerExpr.split("\\^");
                
                for (String term : terms) {
                    term = term.trim();
                    if (term.isEmpty()) continue;
                    
                    // Build control qubits string for this term
                    StringBuilder controlsBuilder = new StringBuilder("[");
                    boolean firstControl = true;
                    
                    // Split by AND (*) to get individual variables
                    String[] vars = term.split("\\*");
                    for (String var : vars) {
                        var = var.trim();
                        if (var.length() == 1) {
                            char varChar = var.charAt(0);
                            // Map variable to qubit index (A=0, B=1, C=2, etc.)
                            int varIndex = varChar - 'A';
                            if (varIndex >= 0 && varIndex < numInputQubits) {
                                if (!firstControl) {
                                    controlsBuilder.append(",");
                                }
                                controlsBuilder.append(inputQubitIndices[varIndex]);
                                firstControl = false;
                            }
                        }
                    }
                    controlsBuilder.append("]");
                    
                    // Create CNOT gate with these controls and the target qubit
                    String controls = controlsBuilder.toString();
                    String targets = "[" + targetQubit + "]";
                    
                    if (!controls.equals("[]")) { // Only add if there are actual controls
                        cnotGates.add(new GateOperation("X", controls, targets, getLineNumber()));
                    }
                }
            }
            
            // Add final NOT gate if output should be negated
            if (negateOutput) {
                cnotGates.add(new GateOperation("X", "[]", "[" + targetQubit + "]", getLineNumber()));
            }
            
            return cnotGates;
            
        } catch (Exception e) {
            e.printStackTrace();
            return new ArrayList<>();
        }
    }
    
    /**
     * Generate oracle matrix using the boolean function approach (like DrawBooleanFunction)
     * This converts the marked states into a Reed-Muller expression and applies CNOT gates
     */
    public Matrix generateOracleMatrixCNOT(Map<String, Matrix> customMatrices) {
        try {
            // Parse input qubits to get the number of inputs
            int[] inputQubitIndices = parseAllQubitIndices(inputQubits);
            int numInputQubits = inputQubitIndices.length;
            
            // Parse output qubit
            int[] outputQubitIndices = parseAllQubitIndices(outputQubit);
            if (outputQubitIndices.length != 1) {
                throw new IllegalArgumentException("Oracle must have exactly one output qubit");
            }
            
            // Use the boolean function approach to generate the oracle
            java.util.Vector<Integer> markedStatesVector = new java.util.Vector<>(markedStates);
            
            // Create BooleanExpr to convert marked states to Reed-Muller form
            Engine.OracleBooleanExpression booleanExpr = new Engine.OracleBooleanExpression(numInputQubits, markedStatesVector);
            
            String reedMullerExpr = booleanExpr.getExpr();
            boolean negateOutput = booleanExpr.isNegated();
            
            
            // The oracle should return an identity matrix since the actual CNOT operations
            // will be generated by the DrawBooleanFunction approach
            // For now, we'll create a simple CNOT-based oracle manually
            
            // Total qubits involved (inputs + output)
            int totalQubits = numInputQubits + 1;
            int matrixSize = 1 << totalQubits; // 2^totalQubits
            
            // Create identity matrix
            Matrix oracleMatrix = new Matrix(matrixSize, matrixSize);
            for (int i = 0; i < matrixSize; i++) {
                oracleMatrix.setElement(i, i, new Complex(1, 0));
            }
            
            // For each marked state, apply controlled-NOT operation
            // The output qubit is flipped when the input qubits match the marked state
            for (Integer markedState : markedStates) {
                if (markedState >= 0 && markedState < (1 << numInputQubits)) {
                    // For the marked input state, swap the output qubit states
                    int inputWithOutput0 = markedState << 1; // Input state with output = 0
                    int inputWithOutput1 = (markedState << 1) | 1; // Input state with output = 1
                    
                    // Swap the matrix rows to implement CNOT behavior
                    for (int col = 0; col < matrixSize; col++) {
                        Complex temp = oracleMatrix.getElement(inputWithOutput0, col);
                        oracleMatrix.setElement(inputWithOutput0, col, 
                                              oracleMatrix.getElement(inputWithOutput1, col));
                        oracleMatrix.setElement(inputWithOutput1, col, temp);
                    }
                }
            }
            
            return oracleMatrix;
            
        } catch (Exception e) {
            e.printStackTrace();
            
            // Fallback: return identity matrix
            int[] inputQubitIndices = parseAllQubitIndices(inputQubits);
            int numInputQubits = inputQubitIndices.length;
            int totalQubits = numInputQubits + 1;
            int matrixSize = 1 << totalQubits;
            
            Matrix identityMatrix = new Matrix(matrixSize, matrixSize);
            for (int i = 0; i < matrixSize; i++) {
                identityMatrix.setElement(i, i, new Complex(1, 0));
            }
            return identityMatrix;
        }
    }
    
    @Override
    public boolean isOracle() {
        return true;
    }
    
    @Override
    public String toString() {
        return String.format("L%d: ORACLE inputs%s output%s marked%s", 
                           getLineNumber(), inputQubits, outputQubit, markedStates);
    }
}
