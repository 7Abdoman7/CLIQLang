package Engine;

import java.util.Vector;

public final class OracleInputTransform {

    // Private constructor to prevent instantiation of this utility class
    private OracleInputTransform() {}

    /**
     * Transforms a vector of standard minterm indices (truth table '1's)
     * into a vector of Reed-Muller minterm indices.
     * Uses an optimized Fast Walsh-Hadamard Transform approach for better scalability.
     *
     * @param numVars The number of input variables for the Boolean function.
     * @param originalMinterms A Vector of Integers representing the decimal indices
     *                         (0 to 2^numVars - 1) where the original Boolean function is true.
     * @return A Vector of Integers representing the Reed-Muller minterm indices.
     */
    public static Vector<Integer> transform(int numVars, Vector<Integer> originalMinterms) {
        if (numVars <= 0) {
            return new Vector<>();
        }
        
        // Use the fixed optimized implementation for better performance
        return OracleInputTransformFixed.transform(numVars, originalMinterms);
    }
    
}