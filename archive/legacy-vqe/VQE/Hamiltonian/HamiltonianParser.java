package CLIQ.VQE.Hamiltonian;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Parses Hamiltonian strings into Hamiltonian objects.
 * Supports various Hamiltonian formats and notations.
 */
public class HamiltonianParser {
    
    private static final Pattern TERM_PATTERN = Pattern.compile(
        "([+-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?)\\s*\\*\\s*([IXYZ0-9]+)"
    );
    
    private static final Pattern COEFFICIENT_PATTERN = Pattern.compile(
        "([+-]?\\d*\\.?\\d+(?:[eE][+-]?\\d+)?)"
    );
    
    /**
     * Parses a Hamiltonian string into a Hamiltonian object.
     * 
     * @param hamiltonianString Hamiltonian string (e.g., "0.5*Z0 + 0.3*X1 + 0.2*Y0Y1")
     * @return Parsed Hamiltonian
     * @throws IllegalArgumentException if parsing fails
     */
    public Hamiltonian parse(String hamiltonianString) {
        if (hamiltonianString == null || hamiltonianString.trim().isEmpty()) {
            throw new IllegalArgumentException("Hamiltonian string cannot be null or empty");
        }
        
        // Clean up the string
        String cleanedString = hamiltonianString.trim();
        
        // Handle implicit coefficients (e.g., "Z0" -> "1.0*Z0")
        cleanedString = addImplicitCoefficients(cleanedString);
        
        // Split into terms
        String[] termStrings = splitIntoTerms(cleanedString);
        
        // Parse each term
        List<PauliOperator> terms = new ArrayList<>();
        for (String termString : termStrings) {
            PauliOperator term = parseTerm(termString.trim());
            if (term != null) {
                terms.add(term);
            }
        }
        
        if (terms.isEmpty()) {
            throw new IllegalArgumentException("No valid terms found in Hamiltonian: " + hamiltonianString);
        }
        
        return new Hamiltonian(terms);
    }
    
    /**
     * Adds implicit coefficients to terms that don't have them.
     */
    private String addImplicitCoefficients(String hamiltonianString) {
        // Replace terms like "Z0" with "1.0*Z0" and "-X1" with "-1.0*X1"
        return hamiltonianString
            .replaceAll("(^|\\s+)([IXYZ][IXYZ0-9]*)", "$11.0*$2")
            .replaceAll("(^|\\s+)-([IXYZ][IXYZ0-9]*)", "$1-1.0*$2");
    }
    
    /**
     * Splits Hamiltonian string into individual terms.
     */
    private String[] splitIntoTerms(String hamiltonianString) {
        // Split by + and - signs, but keep the sign with the term
        List<String> terms = new ArrayList<>();
        StringBuilder currentTerm = new StringBuilder();
        
        for (int i = 0; i < hamiltonianString.length(); i++) {
            char c = hamiltonianString.charAt(i);
            
            if (c == '+' || c == '-') {
                // Save previous term if it exists
                if (currentTerm.length() > 0) {
                    terms.add(currentTerm.toString());
                    currentTerm.setLength(0);
                }
                // Start new term with sign
                currentTerm.append(c);
            } else {
                currentTerm.append(c);
            }
        }
        
        // Add the last term
        if (currentTerm.length() > 0) {
            terms.add(currentTerm.toString());
        }
        
        return terms.toArray(new String[0]);
    }
    
    /**
     * Parses a single term string.
     */
    private PauliOperator parseTerm(String termString) {
        if (termString.isEmpty()) {
            return null;
        }
        
        Matcher matcher = TERM_PATTERN.matcher(termString);
        if (!matcher.find()) {
            throw new IllegalArgumentException("Invalid term format: " + termString);
        }
        
        try {
            double coefficient = Double.parseDouble(matcher.group(1));
            String pauliString = matcher.group(2);
            
            // Validate Pauli string
            validatePauliString(pauliString);
            
            return new PauliOperator(coefficient, pauliString);
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException("Invalid coefficient in term: " + termString, e);
        }
    }
    
    /**
     * Validates a Pauli string.
     */
    private void validatePauliString(String pauliString) {
        if (pauliString.isEmpty()) {
            throw new IllegalArgumentException("Pauli string cannot be empty");
        }
        
        // Check that all characters are valid
        for (int i = 0; i < pauliString.length(); i++) {
            char c = pauliString.charAt(i);
            if (c != 'I' && c != 'X' && c != 'Y' && c != 'Z' && !Character.isDigit(c)) {
                throw new IllegalArgumentException("Invalid character in Pauli string: " + c + " in " + pauliString);
            }
        }
        
        // Check that Pauli operators are followed by qubit indices
        Pattern pattern = Pattern.compile("([IXYZ])(\\d+)");
        Matcher matcher = pattern.matcher(pauliString);
        
        boolean foundValidPauli = false;
        
        while (matcher.find()) {
            foundValidPauli = true;
            String pauli = matcher.group(1);
            String index = matcher.group(2);
            
            // Validate qubit index
            try {
                int qubitIndex = Integer.parseInt(index);
                if (qubitIndex < 0) {
                    throw new IllegalArgumentException("Negative qubit index: " + qubitIndex);
                }
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid qubit index: " + index);
            }
        }
        
        // Check that we have at least one valid Pauli-qubit pair
        if (!foundValidPauli) {
            throw new IllegalArgumentException("No valid Pauli operators found in: " + pauliString);
        }
    }
    
    /**
     * Parses multiple Hamiltonian strings.
     * 
     * @param hamiltonianStrings Array of Hamiltonian strings
     * @return Array of parsed Hamiltonians
     */
    public Hamiltonian[] parseMultiple(String[] hamiltonianStrings) {
        if (hamiltonianStrings == null) {
            return new Hamiltonian[0];
        }
        
        Hamiltonian[] result = new Hamiltonian[hamiltonianStrings.length];
        for (int i = 0; i < hamiltonianStrings.length; i++) {
            result[i] = parse(hamiltonianStrings[i]);
        }
        
        return result;
    }
    
    /**
     * Validates a Hamiltonian string without fully parsing it.
     * 
     * @param hamiltonianString String to validate
     * @return True if string appears to be valid
     */
    public boolean isValid(String hamiltonianString) {
        try {
            parse(hamiltonianString);
            return true;
        } catch (Exception e) {
            return false;
        }
    }
}