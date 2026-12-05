package CLIQ.VQE.Hamiltonian;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Represents a Pauli operator term in a Hamiltonian.
 * Contains coefficient and Pauli string (e.g., "0.5*X0Y1").
 */
public class PauliOperator {
    
    private final double coefficient;
    private final String pauliString;
    private final int numQubits;
    
    /**
     * Creates a new Pauli operator.
     * 
     * @param coefficient Numerical coefficient
     * @param pauliString Pauli string (e.g., "X0Y1", "Z0", "I0I1")
     */
    public PauliOperator(double coefficient, String pauliString) {
        this.coefficient = coefficient;
        this.pauliString = pauliString;
        this.numQubits = calculateNumQubits(pauliString);
    }
    
    /**
     * Calculates number of qubits from Pauli string.
     */
    private int calculateNumQubits(String pauliString) {
        // Count unique qubit indices
        Pattern pattern = Pattern.compile("\\d+");
        Matcher matcher = pattern.matcher(pauliString);
        int maxQubit = -1;
        
        while (matcher.find()) {
            int qubitIndex = Integer.parseInt(matcher.group());
            maxQubit = Math.max(maxQubit, qubitIndex);
        }
        
        return maxQubit + 1; // Qubits are 0-indexed
    }
    
    /**
     * Gets the coefficient.
     * 
     * @return Coefficient value
     */
    public double getCoefficient() {
        return coefficient;
    }
    
    /**
     * Gets the Pauli string.
     * 
     * @return Pauli string
     */
    public String getPauliString() {
        return pauliString;
    }
    
    /**
     * Gets the number of qubits.
     * 
     * @return Number of qubits
     */
    public int getNumQubits() {
        return numQubits;
    }
    
    /**
     * Gets the Pauli operator for a specific qubit.
     * 
     * @param qubitIndex Qubit index
     * @return Pauli operator ('I', 'X', 'Y', or 'Z')
     */
    public char getPauliForQubit(int qubitIndex) {
        Pattern pattern = Pattern.compile("([IXYZ])(\\d+)");
        Matcher matcher = pattern.matcher(pauliString);
        
        while (matcher.find()) {
            int index = Integer.parseInt(matcher.group(2));
            if (index == qubitIndex) {
                return matcher.group(1).charAt(0);
            }
        }
        
        return 'I'; // Identity if not specified
    }
    
    /**
     * Checks if this operator acts on the specified qubit.
     * 
     * @param qubitIndex Qubit index to check
     * @return True if operator acts on this qubit
     */
    public boolean actsOnQubit(int qubitIndex) {
        return getPauliForQubit(qubitIndex) != 'I';
    }
    
    /**
     * Gets the full Pauli string as an array of operators.
     * 
     * @return Array of Pauli operators for each qubit
     */
    public char[] getFullPauliString() {
        char[] result = new char[numQubits];
        for (int i = 0; i < numQubits; i++) {
            result[i] = getPauliForQubit(i);
        }
        return result;
    }
    
    /**
     * Creates a string representation.
     * 
     * @return String representation
     */
    @Override
    public String toString() {
        return String.format("%.6f*%s", coefficient, pauliString);
    }
    
    /**
     * Checks equality with another Pauli operator.
     * 
     * @param obj Object to compare
     * @return True if equal
     */
    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        
        PauliOperator that = (PauliOperator) obj;
        return Double.compare(that.coefficient, coefficient) == 0 &&
               pauliString.equals(that.pauliString);
    }
    
    /**
     * Computes hash code.
     * 
     * @return Hash code
     */
    @Override
    public int hashCode() {
        long coeffBits = Double.doubleToLongBits(coefficient);
        return 31 * pauliString.hashCode() + (int) (coeffBits ^ (coeffBits >>> 32));
    }
}