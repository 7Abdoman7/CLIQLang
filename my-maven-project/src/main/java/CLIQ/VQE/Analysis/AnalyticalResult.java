package CLIQ.VQE.Analysis;

import Engine.Matrix;

/**
 * Container for analytical solver results.
 * Stores eigenvalues, eigenvectors, and ground state energy from exact diagonalization.
 */
public class AnalyticalResult {
    
    private final Matrix eigenvalues;
    private final Matrix eigenvectors;
    private final double groundStateEnergy;
    private final Matrix groundStateVector;
    private final int matrixSize;
    private final long computationTime;
    
    /**
     * Creates a new analytical result.
     */
    public AnalyticalResult(Matrix eigenvalues, Matrix eigenvectors, 
                           double groundStateEnergy, Matrix groundStateVector,
                           long computationTime) {
        this.eigenvalues = eigenvalues;
        this.eigenvectors = eigenvectors;
        this.groundStateEnergy = groundStateEnergy;
        this.groundStateVector = groundStateVector;
        this.matrixSize = eigenvalues.n();
        this.computationTime = computationTime;
    }
    
    /**
     * Gets the eigenvalues matrix.
     */
    public Matrix getEigenvalues() {
        return eigenvalues;
    }
    
    /**
     * Gets the eigenvectors matrix.
     */
    public Matrix getEigenvectors() {
        return eigenvectors;
    }
    
    /**
     * Gets the ground state energy.
     */
    public double getGroundStateEnergy() {
        return groundStateEnergy;
    }
    
    /**
     * Gets the ground state vector.
     */
    public Matrix getGroundStateVector() {
        return groundStateVector;
    }
    
    /**
     * Gets the matrix size.
     */
    public int getMatrixSize() {
        return matrixSize;
    }
    
    /**
     * Gets the computation time in milliseconds.
     */
    public long getComputationTime() {
        return computationTime;
    }
    
    /**
     * Gets the number of eigenvalues.
     */
    public int getNumEigenvalues() {
        return eigenvalues.n();
    }
    
    /**
     * Checks if the computation was successful.
     */
    public boolean isValid() {
        return eigenvalues != null && eigenvectors != null && 
               !Double.isNaN(groundStateEnergy) && !Double.isInfinite(groundStateEnergy);
    }
    
    /**
     * Gets a specific eigenvalue by index.
     */
    public double getEigenvalue(int index) {
        if (index < 0 || index >= eigenvalues.n()) {
            throw new IndexOutOfBoundsException("Index " + index + " out of bounds for eigenvalues");
        }
                return (double) eigenvalues.get(index, 0).re();
    }
    
    /**
     * Gets a specific eigenvector by index.
     */
    public Matrix getEigenvector(int index) {
        if (index < 0 || index >= eigenvectors.m()) {
            throw new IndexOutOfBoundsException("Index " + index + " out of bounds for eigenvectors");
        }
        
        Matrix vector = new Matrix(eigenvectors.n(), 1);
        for (int i = 0; i < eigenvectors.n(); i++) {
            vector.setComplex(i, 0, eigenvectors.get(i, index));
        }
        return vector;
    }
    
    /**
     * Returns a summary string of the results.
     */
    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        sb.append("AnalyticalResult {\n");
        sb.append("  matrixSize: ").append(matrixSize).append(",\n");
        sb.append("  groundStateEnergy: ").append(groundStateEnergy).append(",\n");
        sb.append("  computationTime: ").append(computationTime).append(" ms,\n");
        sb.append("  valid: ").append(isValid()).append("\n");
        sb.append("}");
        return sb.toString();
    }
}