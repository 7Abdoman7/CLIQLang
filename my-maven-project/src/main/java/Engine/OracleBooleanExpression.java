package Engine;

import java.io.IOException;
import java.util.ArrayList;
import java.util.Collections; // For sorting if needed
import java.util.List;       // Use List instead of Vector
import java.util.Vector;     // Keep Vector for compatibility if InputTransform needs it
import java.util.stream.Collectors;

public class OracleBooleanExpression {
    private final int numInputVars; // Number of input variables (A, B, C...)
    private final Vector<Integer> originalMinterms; // Indices where the original function is true
    private final Vector<Integer> reedMullerMinterms; // Indices for the Reed-Muller expression terms
    private String reedMullerExpr; // The final expression string (e.g., A*B^C^1)
    private boolean negateOutput; // True if the Reed-Muller expression includes the constant '1' term

    // Standard variable names
    static final char[] VAR_NAMES = {'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H',
                                             'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
                                             'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X',
                                             'Y', 'Z'};

    /**
     * Constructor for BooleanExpr.
     *
     * @param numInputVars The number of input variables for the Boolean function (e.g., 3 for f(A,B,C)).
     * @param originalMinterms A Vector of Integers representing the decimal indices (0 to 2^numInputVars - 1)
     *                         where the original Boolean function evaluates to true.
     * @throws IOException If InputTransform encounters an issue (though unlikely with current implementation).
     * @throws ClassNotFoundException If InputTransform encounters an issue (though unlikely).
     * @throws IllegalArgumentException If numInputVars exceeds the available VAR_NAMES.
     */
    public OracleBooleanExpression(int numInputVars, Vector<Integer> originalMinterms) throws IOException, ClassNotFoundException {
        if (numInputVars <= 0) {
            throw new IllegalArgumentException("Number of input variables must be positive.");
        }
        if (numInputVars > VAR_NAMES.length) {
             throw new IllegalArgumentException("Too many input variables. Maximum supported is " + VAR_NAMES.length);
        }

        this.numInputVars = numInputVars;
        // Make a defensive copy of the input vector
        this.originalMinterms = new Vector<>(originalMinterms);
        Collections.sort(this.originalMinterms); // Ensure sorted order if needed later

        this.reedMullerMinterms = OracleInputTransformFixed.transform(this.numInputVars, this.originalMinterms);

        // --- Generate the Reed-Muller expression string ---
        this.reedMullerExpr = generateReedMullerExpr(this.reedMullerMinterms);
    }

    /**
     * Generates the Reed-Muller polynomial expression string (e.g., "A*B^C^1")
     * from the Reed-Muller minterm indices.
     *
     * @param rmTerms Vector of Reed-Muller minterm indices.
     * @return The expression string.
     */
    private String generateReedMullerExpr(Vector<Integer> rmTerms) {
        StringBuilder exprBuilder = new StringBuilder();
        this.negateOutput = false; // Reset negation flag

        List<Integer> sortedTerms = new ArrayList<>(rmTerms);
        Collections.sort(sortedTerms);

        for (Integer termIndex : sortedTerms) {
            if (termIndex == 0) {
                // The constant term '1' in Reed-Muller corresponds to negating the final output
                this.negateOutput = true;
            } else {
                // Convert index to binary representation (padded with leading zeros)
                String binaryString = padding(Integer.toBinaryString(termIndex));
                StringBuilder termBuilder = new StringBuilder();
                boolean firstVarInTerm = true;

                for (int j = 0; j < binaryString.length(); j++) {
                    if (binaryString.charAt(j) == '1') {
                        if (!firstVarInTerm) {
                            termBuilder.append("*"); // Use '*' as the AND operator symbol
                        }
                        termBuilder.append(VAR_NAMES[j]);
                        firstVarInTerm = false;
                    }
                }

                // If the term wasn't empty (shouldn't be if termIndex > 0)
                if (termBuilder.length() > 0) {
                    if (exprBuilder.length() > 0) {
                        exprBuilder.append("^"); // Use '^' as the XOR operator symbol
                    }
                    exprBuilder.append(termBuilder);
                }
            }
        }

         if (exprBuilder.length() == 0 && !this.negateOutput) {
             return "";
         }


        return exprBuilder.toString();
    }

    /**
     * Pads a binary string with leading zeros to match the number of input variables.
     *
     * @param bin The binary string.
     * @return The padded binary string.
     */
    private String padding(String bin) {
        StringBuilder sb = new StringBuilder(bin);
        while (sb.length() < numInputVars) {
            sb.insert(0, "0");
        }
        // Ensure it doesn't exceed numInputVars if input was somehow too long
        if (sb.length() > numInputVars) {
             return sb.substring(sb.length() - numInputVars);
        }
        return sb.toString();
    }

    /**
     * Gets the generated Reed-Muller expression string (e.g., "A*B^C^1").
     * Returns an empty string if the function is identically zero (no terms and not negated).
     *
     * @return The Reed-Muller expression string.
     */
    public String getExpr() {
        return reedMullerExpr;
    }

    /**
     * Checks if the final output needs to be negated (corresponding to the
     * constant '1' term in the Reed-Muller expansion).
     *
     * @return true if the output should be negated, false otherwise.
     */
    public boolean isNegated() {
        return negateOutput;
    }

    /**
     * Gets the original minterm indices (where the function is '1').
     * For debugging or verification.
     *
     * @return A vector of original minterm indices.
     */
    public Vector<Integer> getOriginalMinterms() {
        return new Vector<>(originalMinterms); // Return a copy
    }

    /**
     * Gets the Reed-Muller minterm indices.
     * For debugging or verification.
     *
     * @return A vector of Reed-Muller minterm indices.
     */
     public Vector<Integer> getReedMullerMinterms() {
        return new Vector<>(reedMullerMinterms); // Return a copy
    }
}