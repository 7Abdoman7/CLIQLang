package Engine.matrix;

import Engine.*;

/**
 * Mathematical operations for Matrix objects.
 * Contains addition, scaling, multiplication, and utility operations.
 */
public class MatrixOperations {

    /**
     * Standard matrix addition.
     */
    public static MatrixCore add(MatrixCore a, MatrixCore b) {
        if (a.n() != b.n() || a.m() != b.m()) {
            throw new IllegalArgumentException("Matrix dimensions must agree for addition.");
        }
        
        MatrixCore result = new MatrixCore(a.n(), a.m());
        for (int i = 0; i < a.n(); i++) {
            for (int j = 0; j < a.m(); j++) {
                Complex sum = a.getElement(i, j).plus(b.getElement(i, j));
                result.setElement(i, j, sum);
            }
        }
        return result;
    }

    /**
     * Standard matrix scaling.
     */
    public static MatrixCore scale(MatrixCore matrix, Complex scalar) {
        MatrixCore result = new MatrixCore(matrix.n(), matrix.m());
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                Complex scaled = matrix.getElement(i, j).times(scalar);
                result.setElement(i, j, scaled);
            }
        }
        return result;
    }

    /**
     * CPU implementation of matrix multiplication
     * @param a First matrix
     * @param b Second matrix
     * @return A new MatrixCore object that is the product of a * b
     */
    public static MatrixCore multiplyCPU(MatrixCore a, MatrixCore b) {
        if (a.m() != b.n()) {
            throw new IllegalArgumentException("Matrix inner dimensions must agree for multiplication.");
        }
        
        MatrixCore result = new MatrixCore(a.n(), b.m());
        for (int i = 0; i < result.n(); i++) {
            for (int j = 0; j < result.m(); j++) {
                Complex sum = new Complex(0,0); // Initialize sum for the element
                for (int k = 0; k < a.m(); k++) {
                    Complex product = a.getElement(i, k).times(b.getElement(k, j));
                    sum.plusEquals(product);
                }
                result.setElement(i, j, sum);
            }
        }
        return result;
    }

    /**
     * Matrix norm calculation.
     */
    public static float norm(MatrixCore matrix) {
        float sum = 0.0f;
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                Complex element = matrix.getElement(i, j);
                sum += element.magnitudeSquared();
            }
        }
        return (float)Math.sqrt(sum);
    }

    /**
     * Check if the matrix is unitary.
     * Unitary means U * U_dagger = I, where U_dagger is the conjugate transpose and I is the identity matrix.
     *
     * @return true if the matrix is unitary, false otherwise.
     */
    public static boolean isUnitary(MatrixCore matrix) {
        if (matrix.n() != matrix.m()) {
            return false; // must be a square matrix
        }
        
        MatrixCore conjugateTranspose = conjugateTranspose(matrix);
        MatrixCore product = multiplyCPU(matrix, conjugateTranspose); // U * U_dagger
        
        return isIdentity(product);
    }

    /**
     * Computes the conjugate transpose (dagger) of a matrix.
     * @return A new MatrixCore object representing the conjugate transpose.
     */
    public static MatrixCore conjugateTranspose(MatrixCore matrix) {
        MatrixCore result = new MatrixCore(matrix.m(), matrix.n());
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                result.setElement(j, i, matrix.getElement(i, j).conjugate());
            }
        }
        return result;
    }

    /**
     * Checks if a matrix is an identity matrix.
     * @return true if the matrix is the identity matrix, false otherwise.
     */
    public static boolean isIdentity(MatrixCore matrix) {
         if (matrix.n() != matrix.m()) {
            return false;
        }
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                Complex expected = (i == j) ? new Complex(1, 0) : new Complex(0, 0);
                if (!matrix.getElement(i, j).equals(expected)) {
                    return false;
                }
            }
        }
        return true;
    }

    /**
     * Parse matrix with expression evaluation
     * @param str Matrix string with expressions like "[e^(pi/4) 0, 0 e^(2*pi/5)]"
     * @return MatrixCore with evaluated expressions
     */
    public static MatrixCore parseMatrixWithExpressions(String str) 
            throws IllegalArgumentException, NumberFormatException {
        try {
            str = str.trim();
            // Remove outer brackets
            if (str.startsWith("[") && str.endsWith("]")) {
                str = str.substring(1, str.length() - 1);
            }
            
            // Split by comma to get rows
            String[] rows = str.split(",");
            int numRows = rows.length;
            
            // Parse first row to determine number of columns
            String[] firstRowElements = rows[0].trim().split("\\s+");
            int numCols = firstRowElements.length;
            
            MatrixCore result = new MatrixCore(numRows, numCols);
            
            for (int i = 0; i < numRows; i++) {
                String[] elements = rows[i].trim().split("\\s+");
                if (elements.length != numCols) {
                    throw new IllegalArgumentException("Matrix rows have different dimensions!");
                }
                
                for (int j = 0; j < numCols; j++) {
                    Complex value = MatrixExpressionEvaluator.evaluateExpression(elements[j]);
                    result.setElement(i, j, value);
                }
            }
            
            return result;
        } catch (Exception e) {
            throw new IllegalArgumentException("Failed to parse matrix: " + e.getMessage());
        }
    }

    /**
     * Parses a matrix from a string. The matrix given by [a b c, d e f, g h i]
     * is parsed into
     * </p>
     * <tt>
     * <p>
     * a b c
     * </p>
     * <p>
     * d e f
     * </p>
     * <p>
     * g h i
     * </p>
     * The method throws an IllegalArgumentException of a NumberFormatException if
     * the parse process fails.
     * 
     * @return matrix
     */
    public static MatrixCore parseMatrix(String str)
            throws IllegalArgumentException, NumberFormatException {
        MatrixCore matrix = null;

        int pos1 = 0, pos2 = 0;
        int k = 0;
        int n = 0, m = 0;

        try {
            // check & remove brackets
            if ((str.charAt(0) == '[') && (str.charAt(str.length() - 1) == ']'))
                str = str.substring(1, str.length() - 1);
            else
                throw new IllegalArgumentException("proper brakets expected: " + str);
        } catch (Exception e) {
            throw new IllegalArgumentException("proper brakets expected: " + str);
        }

        str = str.trim();
        str = str.concat(",");

        for (int i = 0; i < str.length(); i++) {
            if (str.charAt(i) == ',')
                n++;
        }
        matrix = new MatrixCore(n, 1);

        for (int i = 0; i < str.length(); i++) {
            if (str.charAt(i) == ',') {
                pos2 = i;

                // exceptions thrown by parseVector!
                Vect temp = Vect.parseVector("[" + str.substring(pos1, pos2) + "]");

                m = temp.dimension;
                matrix.data[k] = new Complex[m];
                if (k == 0)
                    matrix.m = m;
                else {
                    if (m != matrix.m)
                        throw new IllegalArgumentException("matrix rows have different dimensions!");
                }

                for (int j = 0; j < matrix.m; j++) {
                    matrix.data[k][j] = new Complex(temp.data[j]);
                }
                pos1 = pos2 + 1;
                k++;
            }
        }
        return matrix;
    }
}