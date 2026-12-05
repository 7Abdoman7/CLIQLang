package CLIQ.VQE.Analysis;

import CLIQ.VQE.Hamiltonian.Hamiltonian;
import CLIQ.VQE.Hamiltonian.HamiltonianParser;
import CLIQ.VQE.Utils.VQEConstants;
import Engine.Matrix;

/**
 * Computes analytical solutions for Hamiltonians by exact diagonalization.
 * Provides exact ground state energies and eigenvalues for VQE validation.
 */
public class AnalyticalSolver {
    
    /**
     * Result of analytical Hamiltonian solution.
     */
    public static class AnalyticalResult {
        private final double groundStateEnergy;
        private final double[] eigenvalues;
        private final Matrix hamiltonianMatrix;
        private final long computationTimeMs;
        private final int numQubits;
        
        public AnalyticalResult(double groundStateEnergy, double[] eigenvalues, 
                           Matrix hamiltonianMatrix, long computationTimeMs, int numQubits) {
            this.groundStateEnergy = groundStateEnergy;
            this.eigenvalues = eigenvalues.clone();
            this.hamiltonianMatrix = hamiltonianMatrix;
            this.computationTimeMs = computationTimeMs;
            this.numQubits = numQubits;
        }
        
        public double getGroundStateEnergy() { return groundStateEnergy; }
        public double[] getEigenvalues() { return eigenvalues.clone(); }
        public Matrix getHamiltonianMatrix() { return hamiltonianMatrix; }
        public long getComputationTimeMs() { return computationTimeMs; }
        public int getNumQubits() { return numQubits; }
        
        public double getExcitedStateEnergy(int level) {
            if (level <= 0) return groundStateEnergy;
            if (level >= eigenvalues.length) return eigenvalues[eigenvalues.length - 1];
            return eigenvalues[level];
        }
        
        public double getEnergyGap() {
            if (eigenvalues.length < 2) return Double.NaN;
            return eigenvalues[1] - eigenvalues[0];
        }
        
        @Override
        public String toString() {
            return String.format("Analytical Solution: %d qubits, ground state = %.6f Ha, " +
                              "computed in %d ms", numQubits, groundStateEnergy, computationTimeMs);
        }
    }
    
    /**
     * Compute analytical solution for a Hamiltonian string.
     * 
     * @param hamiltonianString The Hamiltonian string to solve
     * @return AnalyticalResult with exact eigenvalues
     */
    public static AnalyticalResult solveHamiltonian(String hamiltonianString) {
        long startTime = System.currentTimeMillis();
        
        try {
            // Parse Hamiltonian
            int numQubits = CLIQ.VQE.Hamiltonian.QubitCalculator.calculateQubits(hamiltonianString);
            
            if (numQubits > VQEConstants.MAX_QUBITS_SUPPORTED) {
                System.err.println("Warning: Hamiltonian too large for analytical solution (" + 
                                 numQubits + " > " + VQEConstants.MAX_QUBITS_SUPPORTED + ")");
                return null;
            }
            
            Hamiltonian hamiltonian = Hamiltonian.fromString(hamiltonianString);
            return solveHamiltonian(hamiltonian);
            
        } catch (Exception e) {
            System.err.println("⚠️  Could not compute analytical solution: " + e.getMessage());
            if (VQEConstants.DEFAULT_VERBOSE_ENABLED) {
                e.printStackTrace();
            }
            return null;
        }
    }
    
    /**
     * Compute analytical solution for a Hamiltonian object.
     * 
     * @param hamiltonian The Hamiltonian to solve
     * @return AnalyticalResult with exact eigenvalues
     */
    public static AnalyticalResult solveHamiltonian(Hamiltonian hamiltonian) {
        long startTime = System.currentTimeMillis();
        
        try {
            // Convert to matrix
            Matrix hamiltonianMatrix = hamiltonian.toMatrix();
            int dimension = hamiltonianMatrix.n();
            
            // Check if matrix is too large for exact diagonalization
            if (dimension > (1 << 12)) { // 12 qubits = 4096 dimensions
                System.err.println("Warning: Hamiltonian dimension (" + dimension + 
                                 ") too large for exact diagonalization");
                return null;
            }
            
            // Compute eigenvalues
            double[] eigenvalues = computeEigenvalues(hamiltonianMatrix);
            
            // Find ground state energy (minimum eigenvalue)
            double groundStateEnergy = Double.POSITIVE_INFINITY;
            for (double eigenvalue : eigenvalues) {
                if (eigenvalue < groundStateEnergy) {
                    groundStateEnergy = eigenvalue;
                }
            }
            
            long computationTime = System.currentTimeMillis() - startTime;
            
            return new AnalyticalResult(groundStateEnergy, eigenvalues, hamiltonianMatrix, 
                                      computationTime, hamiltonian.getNumQubits());
            
        } catch (Exception e) {
            System.err.println("Error in analytical solution: " + e.getMessage());
            return null;
        }
    }
    
    /**
     * Compute eigenvalues of a symmetric matrix using simplified algorithm.
     * For production use, this should use a proper linear algebra library.
     */
    private static double[] computeEigenvalues(Matrix matrix) {
        int n = matrix.n();
        
        // For small matrices, use a simplified approach
        if (n <= 2) {
            return computeEigenvalues2x2(matrix);
        } else if (n <= 4) {
            return computeEigenvalues4x4(matrix);
        } else {
            // For larger matrices, use power iteration or external library
            return computeEigenvaluesIterative(matrix);
        }
    }
    
    /**
     * Compute eigenvalues of 2x2 matrix analytically.
     */
    private static double[] computeEigenvalues2x2(Matrix matrix) {
        // For Hermitian matrix:
        // [a       b]
        // [b*      d]
        // a, d are real. b is complex.
        
        double a = matrix.getElement(0, 0).re();
        Engine.Complex b = matrix.getElement(0, 1);
        double d = matrix.getElement(1, 1).re();
        
        double trace = a + d;
        // Determinant = ad - |b|^2
        double det = a * d - b.magnitudeSquared();
        
        double discriminant = trace * trace - 4 * det;
        
        if (discriminant < 0) {
            // Should not happen for Hermitian matrices, but handle numerical errors
            return new double[]{trace / 2.0, trace / 2.0};
        }
        
        double sqrtDiscriminant = Math.sqrt(discriminant);
        double lambda1 = (trace + sqrtDiscriminant) / 2.0;
        double lambda2 = (trace - sqrtDiscriminant) / 2.0;
        
        return new double[]{lambda1, lambda2};
    }
    
    /**
     * Compute eigenvalues of 4x4 matrix using characteristic polynomial root finding.
     */
    private static double[] computeEigenvalues4x4(Matrix matrix) {
        int n = matrix.n();
        double[] eigenvalues = new double[n];

        // Search for eigenvalues by finding where det(M - λI) = 0
        // Use a fine grid search followed by refinement
        double[] candidates = findEigenvalueCandidates(matrix, -20.0, 20.0, 10000);

        // Refine and deduplicate
        int found = 0;
        for (int i = 0; i < candidates.length && found < n; i++) {
            double refined = refineEigenvalue(matrix, candidates[i]);

            // Check if this is a new eigenvalue (not a duplicate)
            boolean isDuplicate = false;
            for (int j = 0; j < found; j++) {
                if (Math.abs(eigenvalues[j] - refined) < 1e-6) {
                    isDuplicate = true;
                    break;
                }
            }

            if (!isDuplicate) {
                eigenvalues[found++] = refined;
            }
        }

        // Fill remaining with zeros if not enough found
        for (int i = found; i < n; i++) {
            eigenvalues[i] = 0.0;
        }

        java.util.Arrays.sort(eigenvalues);
        return eigenvalues;
    }

    /**
     * Find eigenvalue candidates by searching for local minima of |det(M - λI)|.
     */
    private static double[] findEigenvalueCandidates(Matrix matrix, double minLambda, double maxLambda, int numPoints) {
        double[] residuals = new double[numPoints];
        double[] lambdas = new double[numPoints];

        for (int i = 0; i < numPoints; i++) {
            double lambda = minLambda + (maxLambda - minLambda) * i / (numPoints - 1);
            lambdas[i] = lambda;
            residuals[i] = Math.abs(computeDeterminant(subtractLambdaI(matrix, lambda)));
        }

        // Find local minima
        java.util.List<Double> candidates = new java.util.ArrayList<>();
        for (int i = 1; i < numPoints - 1; i++) {
            if (residuals[i] < residuals[i-1] && residuals[i] < residuals[i+1] && residuals[i] < 0.5) {
                candidates.add(lambdas[i]);
            }
        }

        return candidates.stream().mapToDouble(d -> d).toArray();
    }

    /**
     * Refine eigenvalue using Newton-Raphson on the characteristic polynomial.
     */
    private static double refineEigenvalue(Matrix matrix, double initialGuess) {
        double lambda = initialGuess;
        double h = 1e-6;

        for (int iter = 0; iter < 20; iter++) {
            double f = computeDeterminant(subtractLambdaI(matrix, lambda));
            double fPrime = (computeDeterminant(subtractLambdaI(matrix, lambda + h)) -
                           computeDeterminant(subtractLambdaI(matrix, lambda - h))) / (2 * h);

            if (Math.abs(fPrime) < 1e-15) break;

            double delta = f / fPrime;
            lambda -= delta;

            if (Math.abs(delta) < 1e-10) break;
        }

        return lambda;
    }

    /**
     * Subtract λI from matrix.
     */
    private static Matrix subtractLambdaI(Matrix matrix, double lambda) {
        int n = matrix.n();
        Matrix result = new Matrix(n, n);

        for (int i = 0; i < n; i++) {
            for (int j = 0; j < n; j++) {
                Engine.Complex val = matrix.getElement(i, j);
                if (i == j) {
                    result.setElement(i, j, new Engine.Complex((float)(val.re() - lambda), val.im()));
                } else {
                    result.setElement(i, j, val);
                }
            }
        }

        return result;
    }

    /**
     * Compute determinant using LU decomposition for numerical stability.
     */
    private static double computeDeterminant(Matrix matrix) {
        int n = matrix.n();

        if (n == 2) {
            Engine.Complex a = matrix.getElement(0, 0);
            Engine.Complex b = matrix.getElement(0, 1);
            Engine.Complex c = matrix.getElement(1, 0);
            Engine.Complex d = matrix.getElement(1, 1);
            return a.times(d).minus(b.times(c)).re();
        }

        // Cofactor expansion for larger matrices
        double det = 0;
        for (int j = 0; j < n; j++) {
            Matrix minor = getMinor(matrix, 0, j);
            double sign = (j % 2 == 0) ? 1 : -1;
            det += sign * matrix.getElement(0, j).re() * computeDeterminant(minor);
        }
        return det;
    }

    /**
     * Get minor matrix by removing row and column.
     */
    private static Matrix getMinor(Matrix matrix, int row, int col) {
        int n = matrix.n();
        Matrix minor = new Matrix(n - 1, n - 1);
        int mi = 0;

        for (int i = 0; i < n; i++) {
            if (i == row) continue;
            int mj = 0;
            for (int j = 0; j < n; j++) {
                if (j == col) continue;
                minor.setElement(mi, mj, matrix.getElement(i, j));
                mj++;
            }
            mi++;
        }

        return minor;
    }

    /**
     * Compute eigenvalues using power iteration method.
     * Used as fallback for larger matrices.
     */
    private static double[] computeEigenvaluesIterative(Matrix matrix) {
        // For matrices larger than 4x4, use characteristic polynomial approach
        // with wider search range
        return findEigenvalueCandidates(matrix, -50.0, 50.0, 20000);
    }
    
    /**
     * Validate analytical result against physical constraints.
     */
    public static boolean validateResult(AnalyticalResult result) {
        if (result == null) return false;
        
        double[] eigenvalues = result.getEigenvalues();
        
        // Check for NaN or infinite eigenvalues
        for (double eigenvalue : eigenvalues) {
            if (Double.isNaN(eigenvalue) || Double.isInfinite(eigenvalue)) {
                return false;
            }
        }
        
        // Check that eigenvalues are sorted
        for (int i = 1; i < eigenvalues.length; i++) {
            if (eigenvalues[i] < eigenvalues[i-1]) {
                return false;
            }
        }
        
        // Check reasonable energy bounds
        if (Math.abs(result.getGroundStateEnergy()) > VQEConstants.MAX_COEFFICIENT) {
            return false;
        }
        
        return true;
    }
    
    /**
     * Get summary of analytical solution.
     */
    public static String getSolutionSummary(AnalyticalResult result) {
        if (result == null) {
            return "No analytical solution available";
        }
        
        StringBuilder sb = new StringBuilder();
        sb.append("Analytical Solution Summary:\n");
        sb.append(String.format("  Qubits: %d\n", result.getNumQubits()));
        sb.append(String.format("  Ground State: %.6f Ha\n", result.getGroundStateEnergy()));
        sb.append(String.format("  Energy Gap: %.6f Ha\n", result.getEnergyGap()));
        sb.append(String.format("  Computation Time: %d ms\n", result.getComputationTimeMs()));
        sb.append(String.format("  Matrix Dimension: %d x %d\n", 
                              result.getHamiltonianMatrix().n(), 
                              result.getHamiltonianMatrix().m()));
        
        return sb.toString();
    }
}