package CLIQ.VQE.Hamiltonian;

import java.util.ArrayList;
import java.util.List;

/**
 * Represents a quantum Hamiltonian as a sum of Pauli operators.
 * Contains methods for Hamiltonian manipulation and analysis.
 */
public class Hamiltonian {
    
    private final List<PauliOperator> terms;
    private int numQubits;
    
    /**
     * Creates a new Hamiltonian.
     * 
     * @param terms List of Pauli operator terms
     */
    public Hamiltonian(List<PauliOperator> terms) {
        this.terms = new ArrayList<>(terms);
        this.numQubits = calculateNumQubits();
    }
    
    /**
     * Creates an empty Hamiltonian.
     */
    public Hamiltonian() {
        this.terms = new ArrayList<>();
        this.numQubits = 0;
    }
    
    /**
     * Calculates the number of qubits from all terms.
     */
    private int calculateNumQubits() {
        int maxQubits = 0;
        for (PauliOperator term : terms) {
            maxQubits = Math.max(maxQubits, term.getNumQubits());
        }
        return maxQubits;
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
     * Gets all Pauli operator terms.
     * 
     * @return List of terms
     */
    public List<PauliOperator> getTerms() {
        return new ArrayList<>(terms);
    }
    
    /**
     * Adds a Pauli operator term.
     * 
     * @param term Pauli operator to add
     */
    public void addTerm(PauliOperator term) {
        terms.add(term);
        // Update numQubits if necessary
        numQubits = Math.max(numQubits, term.getNumQubits());
    }
    
    /**
     * Removes a Pauli operator term.
     * 
     * @param term Pauli operator to remove
     * @return True if term was removed
     */
    public boolean removeTerm(PauliOperator term) {
        return terms.remove(term);
    }
    
    /**
     * Gets the number of terms.
     * 
     * @return Number of terms
     */
    public int getNumTerms() {
        return terms.size();
    }
    
    /**
     * Gets a specific term by index.
     * 
     * @param index Term index
     * @return Pauli operator at index
     */
    public PauliOperator getTerm(int index) {
        if (index < 0 || index >= terms.size()) {
            throw new IndexOutOfBoundsException("Index " + index + " out of bounds for " + terms.size() + " terms");
        }
        return terms.get(index);
    }
    
    /**
     * Checks if Hamiltonian is empty.
     * 
     * @return True if no terms
     */
    public boolean isEmpty() {
        return terms.isEmpty();
    }
    
    /**
     * Creates a string representation.
     * 
     * @return String representation
     */
    @Override
    public String toString() {
        if (terms.isEmpty()) {
            return "0";
        }
        
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < terms.size(); i++) {
            if (i > 0) {
                sb.append(" + ");
            }
            sb.append(terms.get(i).toString());
        }
        
        return sb.toString();
    }
    
    /**
     * Checks equality with another Hamiltonian.
     * 
     * @param obj Object to compare
     * @return True if equal
     */
    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        
        Hamiltonian that = (Hamiltonian) obj;
        return terms.equals(that.terms);
    }
    
    /**
     * Computes hash code.
     * 
     * @return Hash code
     */
    @Override
    public int hashCode() {
        return terms.hashCode();
    }
    
    /**
     * Creates a copy of this Hamiltonian.
     * 
     * @return Copy of Hamiltonian
     */
    public Hamiltonian copy() {
        return new Hamiltonian(this.terms);
    }
    
    /**
     * Gets the maximum coefficient magnitude.
     * 
     * @return Maximum absolute coefficient
     */
    public double getMaxCoefficientMagnitude() {
        double maxCoeff = 0.0;
        for (PauliOperator term : terms) {
            maxCoeff = Math.max(maxCoeff, Math.abs(term.getCoefficient()));
        }
        return maxCoeff;
    }
    
    /**
     * Normalizes all coefficients by a factor.
     * 
     * @param factor Normalization factor
     */
    public void normalize(double factor) {
        if (factor == 0.0) {
            throw new IllegalArgumentException("Normalization factor cannot be zero");
        }
        
        List<PauliOperator> normalizedTerms = new ArrayList<>();
        for (PauliOperator term : terms) {
            double newCoeff = term.getCoefficient() / factor;
            normalizedTerms.add(new PauliOperator(newCoeff, term.getPauliString()));
        }
        
        terms.clear();
        terms.addAll(normalizedTerms);
    }
}