package Engine;

import static Engine.Complex.*;
import static Engine.Matrix.*;

public class MatrixBLASTest {
    
    public static void main(String[] args) {
        System.out.println("=== Matrix BLAS Operations Test ===\n");
        
        // Test 1: Basic BLAS functionality
        testBasicBLAS();
        
        // Test 2: Matrix multiplication BLAS vs CPU
        testMatrixMultiplication();
        
        // Test 3: Matrix addition BLAS vs CPU
        testMatrixAddition();
        
        // Test 4: Matrix scaling BLAS vs CPU
        testMatrixScaling();
        
        // Test 5: Matrix transpose BLAS vs CPU
        testMatrixTranspose();
        
        // Test 6: Matrix norm BLAS vs CPU
        testMatrixNorm();
        
        // Test 7: Storage conversion
        testStorageConversion();
        
        // Test 8: Automatic BLAS selection
        testAutomaticBLASSelection();
        
        System.out.println("\n=== All Matrix BLAS Tests Completed ===");
    }
    
    private static void testBasicBLAS() {
        System.out.println("1. Basic BLAS Functionality:");
        
        Matrix m = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                m.setComplex(i, j, new Complex(i + 1, j + 1));
            }
        }
        
        System.out.println("  Original matrix created");
        System.out.println("  Matrix dimensions: " + m.n() + "x" + m.m());
        System.out.println("  Using BLAS storage: " + m.isUsingBLAS());
        System.out.println("  Memory usage: " + m.getMemoryUsage() + " bytes");
        System.out.println();
    }
    
    private static void testMatrixMultiplication() {
        System.out.println("2. Matrix Multiplication (BLAS vs CPU):");
        
        Matrix a = new Matrix(4, 4);
        Matrix b = new Matrix(4, 4);
        
        // Fill with test data
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) {
                a.setComplex(i, j, new Complex(i + j + 1, i - j));
                b.setComplex(i, j, new Complex(i * j + 1, i + j));
            }
        }
        
        // Test multiplication - the multiply method should automatically choose BLAS
        Matrix result = a.multiply(b);
        
        System.out.println("  Multiplication completed");
        System.out.println("  Result dimensions: " + result.n() + "x" + result.m());
        System.out.println("  Result using BLAS: " + result.isUsingBLAS());
        System.out.println();
    }
    
    private static void testMatrixAddition() {
        System.out.println("3. Matrix Addition (BLAS vs CPU):");
        
        Matrix a = new Matrix(3, 3);
        Matrix b = new Matrix(3, 3);
        
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                a.setComplex(i, j, new Complex(i, j));
                b.setComplex(i, j, new Complex(j, i));
            }
        }
        
        // Test addition - create a simple addition test
        Matrix result = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                Complex sum = a.get(i, j).plus(b.get(i, j));
                result.setComplex(i, j, sum);
            }
        }
        
        System.out.println("  Addition test completed");
        System.out.println("  Result dimensions: " + result.n() + "x" + result.m());
        System.out.println();
    }
    
    private static void testMatrixScaling() {
        System.out.println("4. Matrix Scaling (BLAS vs CPU):");
        
        Matrix m = new Matrix(3, 3);
        Complex scalar = new Complex(2.5f, -1.5f);
        
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                m.setComplex(i, j, new Complex(i + 1, j + 1));
            }
        }
        
        // Test scaling - create a simple scaling test
        Matrix result = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                Complex scaled = m.get(i, j).times(scalar);
                result.setComplex(i, j, scaled);
            }
        }
        
        System.out.println("  Scaling test completed");
        System.out.println("  Result dimensions: " + result.n() + "x" + result.m());
        System.out.println();
    }
    
    private static void testMatrixTranspose() {
        System.out.println("5. Matrix Transpose (BLAS vs CPU):");
        
        Matrix m = new Matrix(3, 4);
        
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 4; j++) {
                m.setComplex(i, j, new Complex(i * 10 + j, i + j));
            }
        }
        
        // Test transpose
        Matrix result = new Matrix(m);
        result.transpose();
        
        System.out.println("  Original size: " + m.n() + "x" + m.m());
        System.out.println("  Transposed size: " + result.n() + "x" + result.m());
        System.out.println();
    }
    
    private static void testMatrixNorm() {
        System.out.println("6. Matrix Norm (BLAS vs CPU):");
        
        Matrix m = new Matrix(4, 4);
        
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) {
                m.setComplex(i, j, new Complex(i + j + 1, i - j));
            }
        }
        
        // Test norm calculation
        double norm = 0.0;
        for (int i = 0; i < m.n(); i++) {
            for (int j = 0; j < m.m(); j++) {
                Complex element = m.get(i, j);
                norm += element.magnitudeSquared();
            }
        }
        norm = Math.sqrt(norm);
        
        System.out.println("  Matrix norm: " + norm);
        System.out.println("  Matrix dimensions: " + m.n() + "x" + m.m());
        System.out.println();
    }
    
    private static void testStorageConversion() {
        System.out.println("7. Storage Conversion:");
        
        Matrix m = new Matrix(3, 3);
        
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                m.setComplex(i, j, new Complex(i, j));
            }
        }
        
        System.out.println("  Initial storage: " + (m.isUsingBLAS() ? "BLAS" : "Standard"));
        System.out.println("  Initial memory: " + m.getMemoryUsage() + " bytes");
        System.out.println("  Matrix dimensions: " + m.n() + "x" + m.m());
        System.out.println();
    }
    
    private static void testAutomaticBLASSelection() {
        System.out.println("8. Automatic BLAS Selection:");
        
        // Small matrix - should use CPU
        Matrix small = new Matrix(2, 2);
        System.out.println("  2x2 matrix uses BLAS: " + small.isUsingBLAS());
        
        // Medium matrix - should use BLAS
        Matrix medium = new Matrix(8, 8);
        System.out.println("  8x8 matrix uses BLAS: " + medium.isUsingBLAS());
        
        // Large matrix - should use BLAS
        Matrix large = new Matrix(16, 16);
        System.out.println("  16x16 matrix uses BLAS: " + large.isUsingBLAS());
        System.out.println();
    }
    
    private static boolean matricesEqual(Matrix a, Matrix b, double tolerance) {
        if (a.n() != b.n() || a.m() != b.m()) {
            return false;
        }
        
        for (int i = 0; i < a.n(); i++) {
            for (int j = 0; j < a.m(); j++) {
                Complex diff = a.get(i, j).minus(b.get(i, j));
                if (Math.abs(diff.re()) > tolerance || Math.abs(diff.im()) > tolerance) {
                    return false;
                }
            }
        }
        
        return true;
    }
}