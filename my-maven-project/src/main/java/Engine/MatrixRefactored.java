package Engine;

import Engine.matrix.*;

/**
 * Refactored Matrix class that combines core functionality, operations, and BLAS optimizations.
 * This replaces the original monolithic Matrix.java with a modular design.
 */
public class MatrixRefactored extends MatrixCore {
    
    private final MatrixBLAS blasOptimizer;
    
    /**
     * constructs a zero (n x m) matrix (n rows, m columns)
     */
    public MatrixRefactored(int n, int m) {
        super(n, m);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * constructs a zero (n x n) matrix
     */
    public MatrixRefactored(int n) {
        super(n);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * clone constructor
     */
    public MatrixRefactored(MathObject o) {
        super(o);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * clone method
     */
    public Object clone() {
        return new MatrixRefactored(this);
    }

    /**
     * Multiplies this matrix with another matrix.
     * @param other The matrix to multiply with
     * @return A new MatrixRefactored object that is the product of this * other.
     * @throws IllegalArgumentException if the inner dimensions of the matrices do not agree.
     */
    public MatrixRefactored multiply(MatrixRefactored other) {
        if (this.m() != other.n()) {
            throw new IllegalArgumentException("Matrix inner dimensions must agree for multiplication.");
        }
        
        // Use BLAS when beneficial, otherwise CPU
        if (BLASOptimizer.shouldUseBLAS(n, m)) {
            return new MatrixRefactored(blasOptimizer.multiplyBLAS(this, other));
        } else {
            return new MatrixRefactored(MatrixOperations.multiplyCPU(this, other));
        }
    }

    /**
     * Standard matrix addition.
     */
    public MatrixRefactored add(MatrixRefactored other) {
        return new MatrixRefactored(MatrixOperations.add(this, other));
    }

    /**
     * BLAS-accelerated matrix addition using ND4J.
     */
    public MatrixRefactored addBLAS(MatrixRefactored other) {
        return new MatrixRefactored(blasOptimizer.addBLAS(this, other));
    }

    /**
     * Standard matrix scaling.
     */
    public MatrixRefactored scale(Complex scalar) {
        return new MatrixRefactored(MatrixOperations.scale(this, scalar));
    }

    /**
     * BLAS-accelerated matrix scaling using ND4J.
     */
    public MatrixRefactored scaleBLAS(Complex scalar) {
        return new MatrixRefactored(blasOptimizer.scaleBLAS(this, scalar));
    }

    /**
     * Matrix norm calculation.
     */
    public float norm() {
        return MatrixOperations.norm(this);
    }

    /**
     * Matrix norm calculation using BLAS.
     */
    public float normBLAS() {
        return blasOptimizer.normBLAS(this);
    }

    /**
     * BLAS-accelerated matrix transpose.
     */
    public MatrixRefactored transposeBLAS() {
        return new MatrixRefactored(blasOptimizer.transposeBLAS(this));
    }

    /**
     * Check if the matrix is unitary.
     */
    public boolean isUnitary() {
        return MatrixOperations.isUnitary(this);
    }

    /**
     * Memory usage monitoring.
     */
    public long getMemoryUsage() {
        return blasOptimizer.getMemoryUsage(this);
    }

    /**
     * Gets BLAS storage status.
     */
    public boolean isUsingBLAS() {
        return blasOptimizer.isUsingBLAS();
    }

    /**
     * Forces BLAS storage mode (for testing).
     */
    public void setBLASEnabled(boolean enabled) {
        blasOptimizer.setBLASEnabled(enabled, this);
    }

    /**
     * Parse matrix with expression evaluation
     */
    public static MatrixRefactored parseMatrixWithExpressions(String str) 
            throws IllegalArgumentException, NumberFormatException {
        return new MatrixRefactored(MatrixOperations.parseMatrixWithExpressions(str));
    }

    /**
     * Parses a matrix from a string.
     */
    public static MatrixRefactored parseMatrix(String str)
            throws IllegalArgumentException, NumberFormatException {
        return new MatrixRefactored(MatrixOperations.parseMatrix(str));
    }

    // Static factory methods for backward compatibility
    
    /**
     * Creates a zero (n x m) matrix (n rows, m columns)
     */
    public static MatrixRefactored create(int n, int m) {
        return new MatrixRefactored(n, m);
    }

    /**
     * Creates a zero (n x n) identity matrix
     */
    public static MatrixRefactored createIdentity(int n) {
        return new MatrixRefactored(n);
    }

    /**
     * Creates a matrix from another MathObject
     */
    public static MatrixRefactored create(MathObject o) {
        return new MatrixRefactored(o);
    }
}