package CLIQ.VQE.Hamiltonian;

import Engine.Matrix;
import Engine.Complex;

/**
 * Represents a single Pauli operator term in a Hamiltonian.
 * Examples: "1.0*Z0*Z1", "-0.25*X0*X1", "0.5*Y0"
 */
public class PauliOperator {
    private final double coefficient;
    private final String[] pauliStrings;  // ["I", "X", "Y", "Z"] for each qubit
    private final int[] qubitIndices;
    private final int numQubits;
    
    /**
     * Create a Pauli operator with coefficient and Pauli strings.
     * 
     * @param coefficient Numerical coefficient
     * @param pauliStrings Array of Pauli operators for each qubit
     * @param qubitIndices Array of qubit indices this operator acts on
     */
    public PauliOperator(double coefficient, String[] pauliStrings, int[] qubitIndices) {
        this.coefficient = coefficient;
        this.pauliStrings = pauliStrings.clone();
        this.qubitIndices = qubitIndices.clone();
        this.numQubits = qubitIndices.length;
        
        validatePauliStrings();
    }
    
    /**
     * Parse a Pauli operator from string format.
     * Examples: "1.0*Z0*Z1", "-0.25*X0*X1", "0.5*Y0"
     * 
     * @param operatorString The string representation
     * @param totalQubits Total number of qubits in the system
     * @return PauliOperator instance
     */
    public static PauliOperator parseFromString(String operatorString, int totalQubits) {
        String cleaned = operatorString.replaceAll("\\s+", "").trim();
        
        // Extract coefficient
        double coeff = 1.0;
        String pauliPart = cleaned;
        
        if (cleaned.contains("*")) {
            String[] parts = cleaned.split("\\*", 2);
            if (parts.length >= 2) {
                try {
                    coeff = Double.parseDouble(parts[0]);
                    pauliPart = parts[1];
                } catch (NumberFormatException e) {
                    // Default coefficient is 1.0
                    coeff = 1.0;
                    pauliPart = cleaned;
                }
            }
        } else {
            // Try to parse the entire string as coefficient (identity operator)
            try {
                coeff = Double.parseDouble(cleaned);
                pauliPart = "I"; // Identity operator
            } catch (NumberFormatException e) {
                coeff = 1.0;
                pauliPart = cleaned;
            }
        }
        
        // Parse Pauli operators and qubit indices
        java.util.List<Integer> qubits = new java.util.ArrayList<>();
        java.util.List<String> paulis = new java.util.ArrayList<>();
        
        java.util.regex.Pattern pattern = java.util.regex.Pattern.compile("([XYZI])(\\d+)");
        java.util.regex.Matcher matcher = pattern.matcher(pauliPart);
        
        while (matcher.find()) {
            String pauli = matcher.group(1);
            int qubit = Integer.parseInt(matcher.group(2));
            
            qubits.add(qubit);
            paulis.add(pauli);
        }
        
        // Handle identity operator
        if (qubits.isEmpty()) {
            return new PauliOperator(coeff, new String[]{"I"}, new int[]{0});
        }
        
        return new PauliOperator(coeff, paulis.toArray(new String[0]), 
                              qubits.stream().mapToInt(i -> i).toArray());
    }
    
    /**
     * Convert this Pauli operator to a matrix representation.
     * Uses the operator's own qubit count for dimension.
     *
     * @return Matrix representation of this operator
     */
    public Matrix toMatrix() {
        return toMatrix(numQubits);
    }

    /**
     * Convert this Pauli operator to a matrix representation with specified total qubits.
     * This is needed when the operator acts on a subset of qubits in a larger system.
     *
     * @param totalQubits Total number of qubits in the system
     * @return Matrix representation of this operator (2^totalQubits x 2^totalQubits)
     */
    public Matrix toMatrix(int totalQubits) {
        // Start with identity matrix for the full system
        Matrix result = createIdentityMatrix(1 << totalQubits);

        // Apply each Pauli operator
        for (int i = 0; i < pauliStrings.length; i++) {
            String pauli = pauliStrings[i];
            int qubit = qubitIndices[i];

            Matrix pauliMatrix = getPauliMatrix(pauli);
            Matrix fullMatrix = embedMatrix(pauliMatrix, qubit, totalQubits);

            result = result.multiply(fullMatrix);
        }

        // Scale by coefficient
        return result.scale(new Engine.Complex((float)coefficient, 0));
    }
    
    /**
     * Get the coefficient of this operator.
     */
    public double getCoefficient() {
        return coefficient;
    }
    
    /**
     * Get the Pauli strings for each qubit.
     */
    public String[] getPauliStrings() {
        return pauliStrings.clone();
    }
    
    /**
     * Get the qubit indices this operator acts on.
     */
    public int[] getQubitIndices() {
        return qubitIndices.clone();
    }
    
    /**
     * Get the number of qubits this operator acts on.
     */
    public int getNumQubits() {
        return numQubits;
    }
    
    /**
     * Get string representation of this operator.
     */
    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        
        if (coefficient != 1.0) {
            sb.append(coefficient);
            if (!pauliStrings[0].equals("I")) {
                sb.append("*");
            }
        }
        
        for (int i = 0; i < pauliStrings.length; i++) {
            if (i > 0) sb.append("*");
            sb.append(pauliStrings[i]);
            sb.append(qubitIndices[i]);
        }
        
        return sb.toString();
    }
    
    /**
     * Validate that all Pauli strings are valid.
     */
    private void validatePauliStrings() {
        for (String pauli : pauliStrings) {
            if (!pauli.equals("I") && !pauli.equals("X") && 
                !pauli.equals("Y") && !pauli.equals("Z")) {
                throw new IllegalArgumentException("Invalid Pauli operator: " + pauli);
            }
        }
    }
    
    /**
     * Create identity matrix of given size.
     */
    private Matrix createIdentityMatrix(int size) {
        Matrix identity = new Matrix(size, size);
        for (int i = 0; i < size; i++) {
            identity.setElement(i, i, new Complex(1.0f, 0.0f));
        }
        return identity;
    }
    
    /**
     * Get matrix representation of single Pauli operator.
     */
    private Matrix getPauliMatrix(String pauli) {
        switch (pauli) {
            case "I":
                return createIdentityMatrix(2);
            case "X":
                Matrix x = new Matrix(2, 2);
                x.setElement(0, 1, new Complex(1.0f, 0.0f));
                x.setElement(1, 0, new Complex(1.0f, 0.0f));
                return x;
            case "Y":
                Matrix y = new Matrix(2, 2);
                y.setElement(0, 1, new Complex(0.0f, -1.0f));
                y.setElement(1, 0, new Complex(0.0f, 1.0f));
                return y;
            case "Z":
                Matrix z = new Matrix(2, 2);
                z.setElement(0, 0, new Complex(1.0f, 0.0f));
                z.setElement(1, 1, new Complex(-1.0f, 0.0f));
                return z;
            default:
                throw new IllegalArgumentException("Unknown Pauli operator: " + pauli);
        }
    }
    
    /**
     * Embed a single-qubit matrix into multi-qubit space.
     */
    private Matrix embedMatrix(Matrix singleQubitMatrix, int targetQubit, int totalQubits) {
        int fullSize = 1 << totalQubits;
        Matrix result = new Matrix(fullSize, fullSize);
        
        // Compute tensor product: I^(target) ⊗ single ⊗ I^(total-target-1)
        Matrix leftIdentity = createIdentityMatrix(1 << targetQubit);
        Matrix rightIdentity = createIdentityMatrix(1 << (totalQubits - targetQubit - 1));
        
        // Build full matrix step by step
        Matrix temp = tensorProduct(leftIdentity, singleQubitMatrix);
        Matrix full = tensorProduct(temp, rightIdentity);
        
        return full;
    }
    
    /**
     * Compute tensor product of two matrices.
     */
    private Matrix tensorProduct(Matrix a, Matrix b) {
        int rowsA = a.n();
        int colsA = a.m();
        int rowsB = b.n();
        int colsB = b.m();
        
        Matrix result = new Matrix(rowsA * rowsB, colsA * colsB);
        
        for (int i = 0; i < rowsA; i++) {
            for (int j = 0; j < colsA; j++) {
                for (int k = 0; k < rowsB; k++) {
                    for (int l = 0; l < colsB; l++) {
                        Complex aVal = a.getElement(i, j);
                        Complex bVal = b.getElement(k, l);
                        Complex product = aVal.times(bVal);
                        
                        int row = i * rowsB + k;
                        int col = j * colsB + l;
                        result.setElement(row, col, product);
                    }
                }
            }
        }
        
        return result;
    }
}