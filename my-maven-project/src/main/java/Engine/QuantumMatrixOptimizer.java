package Engine;

import static Engine.Complex.*;

/**
 * Specialized optimizations for quantum gate matrices.
 * Provides optimized implementations for common quantum operations
 * like Pauli gates, Hadamard, CNOT, and phase gates.
 */
public class QuantumMatrixOptimizer {
    
    // Thresholds for optimization
    private static final int SMALL_MATRIX_THRESHOLD = 4;
    private static final int DIAGONAL_THRESHOLD = 16;
    private static final int SPARSE_THRESHOLD = 8;
    
    /**
     * Optimized matrix multiplication for quantum gates.
     * Detects special matrix types and uses optimized algorithms.
     */
    public static Matrix quantumMultiply(Matrix a, Matrix b) {
        // Detect matrix types
        MatrixType typeA = detectMatrixType(a);
        MatrixType typeB = detectMatrixType(b);
        
        // Use specialized multiplication based on matrix types
        if (typeA == MatrixType.TWO_BY_TWO && typeB == MatrixType.TWO_BY_TWO) {
            return multiplyTwoByTwo(a, b);
        } else if (typeA == MatrixType.DIAGONAL) {
            return multiplyDiagonalLeft(a, b);
        } else if (typeB == MatrixType.DIAGONAL) {
            return multiplyDiagonalRight(a, b);
        } else if (typeA == MatrixType.SPARSE || typeB == MatrixType.SPARSE) {
            return multiplySparse(a, b);
        } else if (typeA == MatrixType.UNITARY && typeB == MatrixType.UNITARY) {
            return multiplyUnitary(a, b);
        }
        
        // Fall back to standard multiplication
        return a.multiply(b);
    }
    
    /**
     * Detects the type of matrix for optimization purposes.
     */
    public static MatrixType detectMatrixType(Matrix m) {
        int n = m.n();
        int rows = m.n();
        int cols = m.m();
        
        // Check for 2x2 matrices (most common quantum gates)
        if (rows == 2 && cols == 2) {
            return MatrixType.TWO_BY_TWO;
        }
        
        // Check for diagonal matrices
        if (isDiagonal(m)) {
            return MatrixType.DIAGONAL;
        }
        
        // Check for sparse matrices
        if (isSparse(m)) {
            return MatrixType.SPARSE;
        }
        
        // Check for unitary matrices
        if (isUnitary(m)) {
            return MatrixType.UNITARY;
        }
        
        return MatrixType.GENERAL;
    }
    
    /**
     * Optimized 2x2 matrix multiplication for quantum gates.
     * Unrolled for maximum performance.
     */
    private static Matrix multiplyTwoByTwo(Matrix a, Matrix b) {
        Matrix result = new Matrix(2, 2);
        
        // Unrolled multiplication for 2x2 matrices
        Complex a00 = a.get(0, 0);
        Complex a01 = a.get(0, 1);
        Complex a10 = a.get(1, 0);
        Complex a11 = a.get(1, 1);
        
        Complex b00 = b.get(0, 0);
        Complex b01 = b.get(0, 1);
        Complex b10 = b.get(1, 0);
        Complex b11 = b.get(1, 1);
        
        // Calculate result elements
        result.setComplex(0, 0, a00.times(b00).plus(a01.times(b10)));
        result.setComplex(0, 1, a00.times(b01).plus(a01.times(b11)));
        result.setComplex(1, 0, a10.times(b00).plus(a11.times(b10)));
        result.setComplex(1, 1, a10.times(b01).plus(a11.times(b11)));
        
        return result;
    }
    
    /**
     * Optimized multiplication with diagonal matrix on the left.
     * D * B = [d_i * b_ij]
     */
    private static Matrix multiplyDiagonalLeft(Matrix diagonal, Matrix b) {
        Matrix result = new Matrix(b.n(), b.m());
        
        for (int i = 0; i < diagonal.n(); i++) {
            Complex diagElement = diagonal.get(i, i);
            for (int j = 0; j < b.m(); j++) {
                result.setComplex(i, j, b.get(i, j).times(diagElement));
            }
        }
        
        return result;
    }
    
    /**
     * Optimized multiplication with diagonal matrix on the right.
     * A * D = [a_ij * d_j]
     */
    private static Matrix multiplyDiagonalRight(Matrix a, Matrix diagonal) {
        Matrix result = new Matrix(a.n(), a.m());
        
        for (int i = 0; i < a.n(); i++) {
            for (int j = 0; j < a.m(); j++) {
                Complex diagElement = diagonal.get(j, j);
                result.setComplex(i, j, a.get(i, j).times(diagElement));
            }
        }
        
        return result;
    }
    
    /**
     * Optimized sparse matrix multiplication.
     * Only processes non-zero elements.
     */
    private static Matrix multiplySparse(Matrix a, Matrix b) {
        Matrix result = new Matrix(a.n(), b.m());
        
        // Find non-zero elements in A
        for (int i = 0; i < a.n(); i++) {
            for (int k = 0; k < a.m(); k++) {
                Complex aElement = a.get(i, k);
                if (!isZero(aElement)) {
                    for (int j = 0; j < b.m(); j++) {
                        Complex bElement = b.get(k, j);
                        if (!isZero(bElement)) {
                            Complex current = result.get(i, j);
                            result.setComplex(i, j, current.plus(aElement.times(bElement)));
                        }
                    }
                }
            }
        }
        
        return result;
    }
    
    /**
     * Optimized unitary matrix multiplication.
     * Takes advantage of unitary properties.
     */
    private static Matrix multiplyUnitary(Matrix a, Matrix b) {
        // For now, use standard multiplication
        // Future optimization: use BLAS with complex conjugate operations
        return a.multiply(b);
    }
    
    /**
     * Creates common quantum gate matrices with optimizations.
     */
    public static class QuantumGates {
        
        // Pauli-X gate (NOT gate)
        public static Matrix pauliX() {
            Matrix gate = new Matrix(2, 2);
            gate.setComplex(0, 1, new Complex(1, 0));
            gate.setComplex(1, 0, new Complex(1, 0));
            return gate;
        }
        
        // Pauli-Y gate
        public static Matrix pauliY() {
            Matrix gate = new Matrix(2, 2);
            gate.setComplex(0, 1, new Complex(0, -1));
            gate.setComplex(1, 0, new Complex(0, 1));
            return gate;
        }
        
        // Pauli-Z gate
        public static Matrix pauliZ() {
            Matrix gate = new Matrix(2, 2);
            gate.setComplex(0, 0, new Complex(1, 0));
            gate.setComplex(1, 1, new Complex(-1, 0));
            return gate;
        }
        
        // Hadamard gate
        public static Matrix hadamard() {
            Matrix gate = new Matrix(2, 2);
            Complex invSqrt2 = new Complex((float)(1.0 / Math.sqrt(2)), 0f);
            gate.setComplex(0, 0, invSqrt2);
            gate.setComplex(0, 1, invSqrt2);
            gate.setComplex(1, 0, invSqrt2);
            gate.setComplex(1, 1, new Complex((float)(-1.0 / Math.sqrt(2)), 0f));
            return gate;
        }
        
        // Phase gate
        public static Matrix phase(double phi) {
            Matrix gate = new Matrix(2, 2);
            gate.setComplex(0, 0, new Complex(1, 0));
            gate.setComplex(1, 1, new Complex((float)Math.cos(phi), (float)Math.sin(phi)));
            return gate;
        }
        
        // CNOT gate (2-qubit)
        public static Matrix cnot() {
            Matrix gate = new Matrix(4, 4);
            gate.setComplex(0, 0, new Complex(1, 0));
            gate.setComplex(1, 1, new Complex(1, 0));
            gate.setComplex(2, 3, new Complex(1, 0));
            gate.setComplex(3, 2, new Complex(1, 0));
            return gate;
        }
        
        // Identity matrix
        public static Matrix identity(int n) {
            Matrix gate = new Matrix(n, n);
            for (int i = 0; i < n; i++) {
                gate.setComplex(i, i, new Complex(1, 0));
            }
            return gate;
        }
    }
    
    // Helper methods
    private static boolean isDiagonal(Matrix m) {
        if (m.n() != m.m()) return false;
        
        for (int i = 0; i < m.n(); i++) {
            for (int j = 0; j < m.m(); j++) {
                if (i != j && !isZero(m.get(i, j))) {
                    return false;
                }
            }
        }
        return true;
    }
    
    private static boolean isSparse(Matrix m) {
        int nonZeroCount = 0;
        int totalElements = m.n() * m.m();
        
        for (int i = 0; i < m.n(); i++) {
            for (int j = 0; j < m.m(); j++) {
                if (!isZero(m.get(i, j))) {
                    nonZeroCount++;
                }
            }
        }
        
        return (double) nonZeroCount / totalElements < 0.3; // Less than 30% non-zero
    }
    
    private static boolean isUnitary(Matrix m) {
        // Simplified check - in practice would verify U * U† = I
        return m.isUnitary();
    }
    
    private static boolean isZero(Complex c) {
        return Math.abs(c.re()) < 1e-12 && Math.abs(c.im()) < 1e-12;
    }
    
    /**
     * Matrix type enumeration for optimization.
     */
    public enum MatrixType {
        GENERAL,      // General dense matrix
        TWO_BY_TWO,   // 2x2 matrix (quantum gates)
        DIAGONAL,     // Diagonal matrix
        SPARSE,        // Sparse matrix
        UNITARY        // Unitary matrix
    }
}