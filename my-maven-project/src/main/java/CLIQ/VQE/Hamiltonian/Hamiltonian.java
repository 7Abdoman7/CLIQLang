package CLIQ.VQE.Hamiltonian;

import Engine.Matrix;
import java.util.List;

/**
 * Complete Hamiltonian representation containing multiple Pauli operators.
 * Provides methods to convert to matrix form and compute properties.
 */
public class Hamiltonian {
    private final List<PauliOperator> operators;
    private final int numQubits;
    private final String originalString;
    
    /**
     * Create a Hamiltonian from list of Pauli operators.
     * 
     * @param operators List of PauliOperator instances
     * @param numQubits Number of qubits in the system
     * @param originalString Original Hamiltonian string for reference
     */
    public Hamiltonian(List<PauliOperator> operators, int numQubits, String originalString) {
        this.operators = List.copyOf(operators);
        this.numQubits = numQubits;
        this.originalString = originalString;
    }
    
    /**
     * Convert Hamiltonian to matrix representation.
     *
     * @return Matrix representation of the Hamiltonian
     */
    public Matrix toMatrix() {
        int dimension = 1 << numQubits;
        Matrix hamiltonianMatrix = new Matrix(dimension, dimension);

        // Sum all Pauli operator matrices (each expanded to full system size)
        for (PauliOperator op : operators) {
            Matrix opMatrix = op.toMatrix(numQubits);  // Pass total system qubits
            hamiltonianMatrix = hamiltonianMatrix.add(opMatrix);
        }

        return hamiltonianMatrix;
    }
    
    /**
     * Get the number of qubits in this Hamiltonian.
     */
    public int getNumQubits() {
        return numQubits;
    }
    
    /**
     * Get the list of Pauli operators.
     */
    public List<PauliOperator> getOperators() {
        return operators;
    }
    
    /**
     * Get the original Hamiltonian string.
     */
    public String getOriginalString() {
        return originalString;
    }
    
    /**
     * Get the number of terms in this Hamiltonian.
     */
    public int getNumTerms() {
        return operators.size();
    }
    
    /**
     * Check if Hamiltonian contains only identity operators.
     */
    public boolean isIdentity() {
        return operators.stream().allMatch(op -> {
            String[] paulis = op.getPauliStrings();
            for (String pauli : paulis) {
                if (!pauli.equals("I")) return false;
            }
            return true;
        });
    }
    
    /**
     * Get the total number of non-identity operators.
     */
    public int getNumNonIdentityTerms() {
        return (int) operators.stream()
                           .filter(op -> !isIdentityOperator(op))
                           .count();
    }
    
    /**
     * Get the number of two-qubit terms.
     */
    public int getNumTwoQubitTerms() {
        return (int) operators.stream()
                           .filter(op -> op.getNumQubits() == 2)
                           .count();
    }
    
    /**
     * Get the number of one-qubit terms.
     */
    public int getNumOneQubitTerms() {
        return (int) operators.stream()
                           .filter(op -> op.getNumQubits() == 1)
                           .count();
    }
    
    /**
     * Check if a Pauli operator is identity.
     */
    private boolean isIdentityOperator(PauliOperator op) {
        String[] paulis = op.getPauliStrings();
        for (String pauli : paulis) {
            if (!pauli.equals("I")) return false;
        }
        return true;
    }
    
    /**
     * Get a summary of the Hamiltonian structure.
     */
    public String getSummary() {
        return String.format("Hamiltonian: %d qubits, %d total terms (%d 1-qubit, %d 2-qubit, %d identity)",
                          numQubits, getNumTerms(), getNumOneQubitTerms(), 
                          getNumTwoQubitTerms(), getNumTerms() - getNumNonIdentityTerms());
    }
    
    /**
     * Create a Hamiltonian from a string.
     * 
     * @param hamiltonianString The Hamiltonian string
     * @return Hamiltonian instance
     */
    public static Hamiltonian fromString(String hamiltonianString) {
        int numQubits = QubitCalculator.calculateQubits(hamiltonianString);
        List<PauliOperator> operators = HamiltonianParser.parse(hamiltonianString, numQubits);
        return new Hamiltonian(operators, numQubits, hamiltonianString);
    }
    
    /**
     * Validate that this Hamiltonian is physically meaningful.
     */
    public boolean isValid() {
        if (operators.isEmpty()) return false;
        if (numQubits <= 0) return false;
        
        // Check for duplicate operators
        for (int i = 0; i < operators.size(); i++) {
            for (int j = i + 1; j < operators.size(); j++) {
                if (areSameOperators(operators.get(i), operators.get(j))) {
                    System.err.println("Warning: Duplicate Pauli operators detected");
                    return false;
                }
            }
        }
        
        return true;
    }
    
    /**
     * Check if two Pauli operators are identical (ignoring coefficient).
     */
    private boolean areSameOperators(PauliOperator op1, PauliOperator op2) {
        if (op1.getNumQubits() != op2.getNumQubits()) return false;
        
        int[] qubits1 = op1.getQubitIndices();
        int[] qubits2 = op2.getQubitIndices();
        String[] paulis1 = op1.getPauliStrings();
        String[] paulis2 = op2.getPauliStrings();
        
        for (int i = 0; i < qubits1.length; i++) {
            if (qubits1[i] != qubits2[i] || !paulis1[i].equals(paulis2[i])) {
                return false;
            }
        }
        
        return true;
    }
    
    @Override
    public String toString() {
        return originalString;
    }
}