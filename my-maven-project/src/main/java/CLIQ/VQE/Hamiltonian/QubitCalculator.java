package CLIQ.VQE.Hamiltonian;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Utility class to calculate the number of qubits from a Hamiltonian string.
 * Extracts the highest qubit index from Pauli operators like Z0, X1, Y2, etc.
 */
public class QubitCalculator {
    
    private static final Pattern QUBIT_PATTERN = Pattern.compile("[XYZ](\\d+)");
    
    /**
     * Calculate the number of qubits from a Hamiltonian string.
     * 
     * @param hamiltonian The Hamiltonian string (e.g., "1.0*Z0*Z1 - 0.25*X0*X1")
     * @return The number of qubits (highest index + 1)
     */
    public static int calculateQubits(String hamiltonian) {
        if (hamiltonian == null || hamiltonian.trim().isEmpty()) {
            throw new IllegalArgumentException("Hamiltonian string cannot be null or empty");
        }
        
        Matcher matcher = QUBIT_PATTERN.matcher(hamiltonian);
        int maxQubit = -1;
        
        while (matcher.find()) {
            try {
                int qubitIndex = Integer.parseInt(matcher.group(1));
                maxQubit = Math.max(maxQubit, qubitIndex);
            } catch (NumberFormatException e) {
                // Skip invalid qubit indices
                System.err.println("Warning: Invalid qubit index found: " + matcher.group(1));
            }
        }
        
        if (maxQubit == -1) {
            throw new IllegalArgumentException("No qubit indices found in Hamiltonian: " + hamiltonian);
        }
        
        return maxQubit + 1; // +1 for 0-based indexing
    }
    
    /**
     * Validate that all qubit indices in the Hamiltonian are within the expected range.
     * 
     * @param hamiltonian The Hamiltonian string
     * @param expectedQubits The expected number of qubits
     * @return true if all indices are valid, false otherwise
     */
    public static boolean validateQubitIndices(String hamiltonian, int expectedQubits) {
        Matcher matcher = QUBIT_PATTERN.matcher(hamiltonian);
        
        while (matcher.find()) {
            try {
                int qubitIndex = Integer.parseInt(matcher.group(1));
                if (qubitIndex >= expectedQubits || qubitIndex < 0) {
                    System.err.println("Invalid qubit index " + qubitIndex + 
                                     " for " + expectedQubits + "-qubit system");
                    return false;
                }
            } catch (NumberFormatException e) {
                return false;
            }
        }
        
        return true;
    }
    
    /**
     * Extract all unique qubit indices from the Hamiltonian.
     * 
     * @param hamiltonian The Hamiltonian string
     * @return Array of unique qubit indices, sorted in ascending order
     */
    public static int[] extractQubitIndices(String hamiltonian) {
        if (hamiltonian == null || hamiltonian.trim().isEmpty()) {
            return new int[0];
        }
        
        Matcher matcher = QUBIT_PATTERN.matcher(hamiltonian);
        java.util.Set<Integer> qubitSet = new java.util.HashSet<>();
        
        while (matcher.find()) {
            try {
                int qubitIndex = Integer.parseInt(matcher.group(1));
                qubitSet.add(qubitIndex);
            } catch (NumberFormatException e) {
                // Skip invalid indices
            }
        }
        
        return qubitSet.stream()
                    .mapToInt(Integer::intValue)
                    .sorted()
                    .toArray();
    }
}