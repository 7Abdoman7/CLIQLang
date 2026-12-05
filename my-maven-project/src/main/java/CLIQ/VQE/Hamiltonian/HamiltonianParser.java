package CLIQ.VQE.Hamiltonian;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Parser for Hamiltonian strings in Pauli representation.
 * Handles strings like: "1.0*Z0*Z1 - 0.25*X0*X1 + 0.5*Y0*Y1 - 2.0*I"
 */
public class HamiltonianParser {
    
    // Pattern to match individual terms in Hamiltonian
    private static final Pattern TERM_PATTERN = 
        Pattern.compile("([+-]?[^+\\-]*)(?=[+-]|$)");
    
    // Pattern to match coefficient and Pauli operators within a term
    private static final Pattern COEFFICIENT_PATTERN = 
        Pattern.compile("^([+-]?\\d*\\.?\\d*)\\*?(.*)$");
    
    /**
     * Parse a Hamiltonian string into a list of Pauli operators.
     * 
     * @param hamiltonianString The Hamiltonian string to parse
     * @param numQubits Number of qubits in the system
     * @return List of PauliOperator instances
     */
    public static List<PauliOperator> parse(String hamiltonianString, int numQubits) {
        if (hamiltonianString == null || hamiltonianString.trim().isEmpty()) {
            throw new IllegalArgumentException("Hamiltonian string cannot be null or empty");
        }
        
        List<PauliOperator> operators = new ArrayList<>();
        String cleaned = hamiltonianString.replaceAll("\\s+", "");
        
        // Split into individual terms
        Matcher termMatcher = TERM_PATTERN.matcher(cleaned);
        
        while (termMatcher.find()) {
            String term = termMatcher.group(1).trim();
            
            if (!term.isEmpty()) {
                try {
                    PauliOperator op = parseTerm(term, numQubits);
                    operators.add(op);
                } catch (Exception e) {
                    System.err.println("Warning: Failed to parse term '" + term + "': " + e.getMessage());
                }
            }
        }
        
        if (operators.isEmpty()) {
            throw new IllegalArgumentException("No valid Pauli operators found in Hamiltonian: " + hamiltonianString);
        }
        
        return operators;
    }
    
    /**
     * Parse a single term from the Hamiltonian.
     * 
     * @param term Single term string (e.g., "1.0*Z0*Z1", "-0.25*X0*X1", "I")
     * @param numQubits Number of qubits
     * @return PauliOperator instance
     */
    private static PauliOperator parseTerm(String term, int numQubits) {
        // Handle leading + sign
        if (term.startsWith("+")) {
            term = term.substring(1);
        }
        
        // Extract coefficient and Pauli part
        Matcher coeffMatcher = COEFFICIENT_PATTERN.matcher(term);
        
        if (!coeffMatcher.matches()) {
            throw new IllegalArgumentException("Invalid term format: " + term);
        }
        
        String coeffStr = coeffMatcher.group(1);
        String pauliPart = coeffMatcher.group(2);
        
        // Parse coefficient
        double coefficient;
        if (coeffStr.isEmpty() || coeffStr.equals("+")) {
            coefficient = 1.0;
        } else if (coeffStr.equals("-")) {
            coefficient = -1.0;
        } else {
            try {
                coefficient = Double.parseDouble(coeffStr);
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid coefficient: " + coeffStr);
            }
        }
        
        // Handle identity operator
        if (pauliPart.isEmpty() || pauliPart.equals("I")) {
            return createIdentityOperator(coefficient, numQubits);
        }
        
        // Parse Pauli operators
        return parsePauliTerm(coefficient, pauliPart, numQubits);
    }
    
    /**
     * Create identity operator for given number of qubits.
     */
    private static PauliOperator createIdentityOperator(double coefficient, int numQubits) {
        String[] pauliStrings = new String[numQubits];
        int[] qubitIndices = new int[numQubits];
        
        for (int i = 0; i < numQubits; i++) {
            pauliStrings[i] = "I";
            qubitIndices[i] = i;
        }
        
        return new PauliOperator(coefficient, pauliStrings, qubitIndices);
    }
    
    /**
     * Parse Pauli operators from term like "Z0*Z1" or "X0*Y1*Z2".
     */
    private static PauliOperator parsePauliTerm(double coefficient, String pauliPart, int numQubits) {
        // Split by * to get individual Pauli operators
        String[] pauliTerms = pauliPart.split("\\*");
        
        List<String> pauliStrings = new ArrayList<>();
        List<Integer> qubitIndices = new ArrayList<>();
        
        for (String pauliTerm : pauliTerms) {
            if (pauliTerm.isEmpty()) continue;
            
            // Extract Pauli operator and qubit index
            Pattern pauliPattern = Pattern.compile("^([XYZI])(\\d+)$");
            Matcher matcher = pauliPattern.matcher(pauliTerm);
            
            if (!matcher.matches()) {
                throw new IllegalArgumentException("Invalid Pauli term: " + pauliTerm);
            }
            
            String pauli = matcher.group(1);
            int qubitIndex = Integer.parseInt(matcher.group(2));
            
            if (qubitIndex >= numQubits || qubitIndex < 0) {
                throw new IllegalArgumentException("Qubit index " + qubitIndex + 
                                           " out of range for " + numQubits + "-qubit system");
            }
            
            pauliStrings.add(pauli);
            qubitIndices.add(qubitIndex);
        }
        
        if (pauliStrings.isEmpty()) {
            throw new IllegalArgumentException("No Pauli operators found in term: " + pauliPart);
        }
        
        return new PauliOperator(coefficient, 
                              pauliStrings.toArray(new String[0]),
                              qubitIndices.stream().mapToInt(i -> i).toArray());
    }
    
    /**
     * Validate Hamiltonian string format.
     * 
     * @param hamiltonianString The string to validate
     * @return true if valid, false otherwise
     */
    public static boolean validateHamiltonian(String hamiltonianString) {
        if (hamiltonianString == null || hamiltonianString.trim().isEmpty()) {
            return false;
        }
        
        try {
            // Try to parse with a reasonable number of qubits
            int estimatedQubits = QubitCalculator.calculateQubits(hamiltonianString);
            parse(hamiltonianString, estimatedQubits);
            return true;
        } catch (Exception e) {
            return false;
        }
    }
    
    /**
     * Get information about parsed Hamiltonian.
     */
    public static HamiltonianInfo getHamiltonianInfo(String hamiltonianString) {
        try {
            int numQubits = QubitCalculator.calculateQubits(hamiltonianString);
            List<PauliOperator> operators = parse(hamiltonianString, numQubits);
            
            int numTerms = operators.size();
            int numTwoQubitTerms = 0;
            int numOneQubitTerms = 0;
            
            for (PauliOperator op : operators) {
                int numQubitsInOp = op.getNumQubits();
                if (numQubitsInOp == 1) {
                    numOneQubitTerms++;
                } else if (numQubitsInOp == 2) {
                    numTwoQubitTerms++;
                }
            }
            
            return new HamiltonianInfo(numQubits, numTerms, numOneQubitTerms, numTwoQubitTerms);
            
        } catch (Exception e) {
            return new HamiltonianInfo(0, 0, 0, 0);
        }
    }
    
    /**
     * Information about a parsed Hamiltonian.
     */
    public static class HamiltonianInfo {
        public final int numQubits;
        public final int numTerms;
        public final int numOneQubitTerms;
        public final int numTwoQubitTerms;
        
        public HamiltonianInfo(int numQubits, int numTerms, int numOneQubitTerms, int numTwoQubitTerms) {
            this.numQubits = numQubits;
            this.numTerms = numTerms;
            this.numOneQubitTerms = numOneQubitTerms;
            this.numTwoQubitTerms = numTwoQubitTerms;
        }
        
        @Override
        public String toString() {
            return String.format("Hamiltonian: %d qubits, %d terms (%d 1-qubit, %d 2-qubit)",
                              numQubits, numTerms, numOneQubitTerms, numTwoQubitTerms);
        }
    }
}