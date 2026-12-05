import CLIQ.VQE.Hamiltonian.*;
import Engine.*;

/**
 * Verify eigenvalues for problematic Hamiltonians.
 */
public class EigenvalueCheck {
    public static void main(String[] args) {
        new Mathlib(); // Initialize

        System.out.println("=== Eigenvalue Verification ===\n");

        // Test 1: Transverse Ising
        checkHamiltonian("Transverse Ising", "-1.0*Z0*Z1 - 0.5*X0 - 0.5*X1");

        // Test 2: Ising Model
        checkHamiltonian("Ising Model", "-1.0*Z0*Z1 + 0.5*X0 + 0.5*X1");

        // Test 3: Heisenberg (known working)
        checkHamiltonian("Heisenberg XXZ", "1.0*X0*X1 + 1.0*Y0*Y1 + 0.5*Z0*Z1");
    }

    private static void checkHamiltonian(String name, String hamiltonianStr) {
        System.out.println("=== " + name + " ===");
        System.out.println("H = " + hamiltonianStr);

        try {
            Hamiltonian h = Hamiltonian.fromString(hamiltonianStr);
            Matrix hMatrix = h.toMatrix();

            System.out.println("\nHamiltonian matrix (4x4):");
            printMatrix(hMatrix);

            // Compute eigenvalues by brute force for 4x4
            double[] eigenvalues = computeEigenvaluesBruteForce(hMatrix);

            System.out.println("\nEigenvalues:");
            double minEig = Double.MAX_VALUE;
            for (int i = 0; i < eigenvalues.length; i++) {
                System.out.printf("  λ%d = %.6f\n", i, eigenvalues[i]);
                if (eigenvalues[i] < minEig) minEig = eigenvalues[i];
            }
            System.out.println("\nGround state energy: " + minEig);
            System.out.println();

        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
            e.printStackTrace();
        }
    }

    private static void printMatrix(Matrix m) {
        for (int i = 0; i < m.n(); i++) {
            System.out.print("  [");
            for (int j = 0; j < m.m(); j++) {
                Complex c = m.getElement(i, j);
                if (Math.abs(c.im()) < 1e-6) {
                    System.out.printf("%8.4f", c.re());
                } else {
                    System.out.printf("%6.2f%+.2fi", c.re(), c.im());
                }
                if (j < m.m() - 1) System.out.print(", ");
            }
            System.out.println("]");
        }
    }

    /**
     * Compute eigenvalues by evaluating characteristic polynomial at many points.
     * This is a brute-force method for verification.
     */
    private static double[] computeEigenvaluesBruteForce(Matrix m) {
        int n = m.n();
        double[] eigenvalues = new double[n];

        // For a 4x4 Hermitian matrix, eigenvalues are real and bounded
        // by the trace norm. Search in range [-10, 10]
        double[] candidates = new double[10000];
        double[] residuals = new double[10000];

        for (int i = 0; i < 10000; i++) {
            double lambda = -10.0 + 20.0 * i / 9999.0;
            candidates[i] = lambda;
            residuals[i] = Math.abs(computeDeterminant(subtractLambdaI(m, lambda)));
        }

        // Find local minima (eigenvalues)
        int found = 0;
        for (int i = 1; i < 9999 && found < n; i++) {
            if (residuals[i] < residuals[i-1] && residuals[i] < residuals[i+1] &&
                residuals[i] < 0.1) {
                eigenvalues[found++] = candidates[i];
            }
        }

        // Sort
        java.util.Arrays.sort(eigenvalues);
        return eigenvalues;
    }

    private static Matrix subtractLambdaI(Matrix m, double lambda) {
        Matrix result = new Matrix(m.n(), m.m());
        for (int i = 0; i < m.n(); i++) {
            for (int j = 0; j < m.m(); j++) {
                Complex val = m.getElement(i, j);
                if (i == j) {
                    result.setElement(i, j, new Complex((float)(val.re() - lambda), val.im()));
                } else {
                    result.setElement(i, j, val);
                }
            }
        }
        return result;
    }

    /**
     * Compute determinant of 4x4 matrix using cofactor expansion.
     */
    private static double computeDeterminant(Matrix m) {
        if (m.n() == 2) {
            Complex a = m.getElement(0, 0);
            Complex b = m.getElement(0, 1);
            Complex c = m.getElement(1, 0);
            Complex d = m.getElement(1, 1);
            return a.times(d).minus(b.times(c)).magnitude();
        }

        double det = 0;
        for (int j = 0; j < m.n(); j++) {
            Matrix minor = getMinor(m, 0, j);
            double sign = (j % 2 == 0) ? 1 : -1;
            det += sign * m.getElement(0, j).re() * computeDeterminant(minor);
        }
        return det;
    }

    private static Matrix getMinor(Matrix m, int row, int col) {
        Matrix minor = new Matrix(m.n() - 1, m.m() - 1);
        int mi = 0;
        for (int i = 0; i < m.n(); i++) {
            if (i == row) continue;
            int mj = 0;
            for (int j = 0; j < m.m(); j++) {
                if (j == col) continue;
                minor.setElement(mi, mj, m.getElement(i, j));
                mj++;
            }
            mi++;
        }
        return minor;
    }
}
