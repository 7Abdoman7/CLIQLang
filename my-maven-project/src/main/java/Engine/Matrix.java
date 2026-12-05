package Engine;

import Engine.matrix.*;

/**
 * Refactored Matrix class that combines core functionality, operations, and BLAS optimizations.
 * This replaces the original monolithic Matrix.java with a modular design.
 * 
 * The original Matrix.java (1048 lines) has been split into:
 * - MatrixCore: Basic data structure and fundamental operations
 * - MatrixOperations: Mathematical operations (add, scale, multiply, etc.)
 * - MatrixBLAS: BLAS/ND4J optimizations
 * - Matrix: Main class that combines all components
 */
public class Matrix extends MatrixCore {
    
    private final MatrixBLAS blasOptimizer;
    
    /**
     * constructs a zero (n x m) matrix (n rows, m columns)
     */
    public Matrix(int n, int m) {
        super(n, m);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * constructs a zero (n x n) matrix
     */
    public Matrix(int n) {
        super(n);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * clone constructor
     */
    public Matrix(MathObject o) {
        super(o);
        this.blasOptimizer = new MatrixBLAS();
        this.blasOptimizer.initializeBLASStorage(this);
    }

    /**
     * clone method
     */
    public Object clone() {
        return new Matrix(this);
    }

    /**
     * Multiplies this matrix with another matrix.
     * @param other The matrix to multiply with
     * @return A new Matrix object that is the product of this * other.
     * @throws IllegalArgumentException if the inner dimensions of the matrices do not agree.
     */
    public Matrix multiply(Matrix other) {
        if (this.m() != other.n()) {
            throw new IllegalArgumentException("Matrix inner dimensions must agree for multiplication.");
        }
        
        // Use BLAS when beneficial, otherwise CPU
        if (BLASOptimizer.shouldUseBLAS(n, m)) {
            return new Matrix(blasOptimizer.multiplyBLAS(this, other));
        } else {
            return new Matrix(MatrixOperations.multiplyCPU(this, other));
        }
    }

    /**
     * Standard matrix addition.
     */
    public Matrix add(Matrix other) {
        return new Matrix(MatrixOperations.add(this, other));
    }

    /**
     * BLAS-accelerated matrix addition using ND4J.
     */
    public Matrix addBLAS(Matrix other) {
        return new Matrix(blasOptimizer.addBLAS(this, other));
    }

    /**
     * Standard matrix scaling.
     */
    public Matrix scale(Complex scalar) {
        return new Matrix(MatrixOperations.scale(this, scalar));
    }

    /**
     * BLAS-accelerated matrix scaling using ND4J.
     */
    public Matrix scaleBLAS(Complex scalar) {
        return new Matrix(blasOptimizer.scaleBLAS(this, scalar));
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
    public Matrix transposeBLAS() {
        return new Matrix(blasOptimizer.transposeBLAS(this));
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
    public static Matrix parseMatrixWithExpressions(String str) 
            throws IllegalArgumentException, NumberFormatException {
        return new Matrix(MatrixOperations.parseMatrixWithExpressions(str));
    }

    /**
     * Parses a matrix from a string.
     */
    public static Matrix parseMatrix(String str)
            throws IllegalArgumentException, NumberFormatException {
        return new Matrix(MatrixOperations.parseMatrix(str));
    }

    // Static factory methods for backward compatibility
    
    /**
     * Creates a zero (n x m) matrix (n rows, m columns)
     */
    public static Matrix create(int n, int m) {
        return new Matrix(n, m);
    }

    /**
     * Creates a zero (n x n) identity matrix
     */
    public static Matrix createIdentity(int n) {
        return new Matrix(n);
    }

    /**
     * Creates a matrix from another MathObject
     */
    public static Matrix create(MathObject o) {
        return new Matrix(o);
    }
}