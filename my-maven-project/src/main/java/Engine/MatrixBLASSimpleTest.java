package Engine;

import static Engine.Complex.*;

public class MatrixBLASSimpleTest {
    
    public static void main(String[] args) {
        System.out.println("=== Simple Matrix BLAS Test ===\n");
        
        // Test basic matrix creation and operations
        testBasicMatrixOperations();
        
        // Test BLAS storage detection
        testBLASStorage();
        
        System.out.println("\n=== Simple Matrix BLAS Test Completed ===");
    }
    
    private static void testBasicMatrixOperations() {
        System.out.println("1. Basic Matrix Operations:");
        
        // Create a 3x3 matrix
        Matrix m = new Matrix(3, 3);
        
        // Set some values
        m.setComplex(0, 0, new Complex(1, 0));
        m.setComplex(0, 1, new Complex(0, 1));
        m.setComplex(0, 2, new Complex(1, 1));
        m.setComplex(1, 0, new Complex(2, 0));
        m.setComplex(1, 1, new Complex(0, 2));
        m.setComplex(1, 2, new Complex(2, 2));
        m.setComplex(2, 0, new Complex(3, 0));
        m.setComplex(2, 1, new Complex(0, 3));
        m.setComplex(2, 2, new Complex(3, 3));
        
        System.out.println("  Matrix created: " + m.n() + "x" + m.m());
        System.out.println("  Element (0,0): " + m.get(0, 0).re() + "+" + m.get(0, 0).im() + "i");
        System.out.println("  Element (1,2): " + m.get(1, 2).re() + "+" + m.get(1, 2).im() + "i");
        System.out.println("  Element (2,1): " + m.get(2, 1).re() + "+" + m.get(2, 1).im() + "i");
        
        // Test matrix multiplication
        Matrix m2 = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                m2.setComplex(i, j, new Complex(i + j, i - j));
            }
        }
        
        Matrix result = m.multiply(m2);
        System.out.println("  Multiplication result: " + result.n() + "x" + result.m());
        System.out.println("  Result element (0,0): " + result.get(0, 0).re() + "+" + result.get(0, 0).im() + "i");
        System.out.println();
    }
    
    private static void testBLASStorage() {
        System.out.println("2. BLAS Storage Detection:");
        
        // Test different matrix sizes
        Matrix small = new Matrix(2, 2);
        Matrix medium = new Matrix(8, 8);
        Matrix large = new Matrix(16, 16);
        
        System.out.println("  2x2 matrix using BLAS: " + small.isUsingBLAS());
        System.out.println("  8x8 matrix using BLAS: " + medium.isUsingBLAS());
        System.out.println("  16x16 matrix using BLAS: " + large.isUsingBLAS());
        
        // Test memory usage
        System.out.println("  2x2 matrix memory: " + small.getMemoryUsage() + " bytes");
        System.out.println("  8x8 matrix memory: " + medium.getMemoryUsage() + " bytes");
        System.out.println("  16x16 matrix memory: " + large.getMemoryUsage() + " bytes");
        
        // Test transpose
        Matrix test = new Matrix(3, 4);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 4; j++) {
                test.setComplex(i, j, new Complex(i * 10 + j, i + j));
            }
        }
        
        Matrix transposed = new Matrix(test);
        transposed.transpose();
        System.out.println("  Original: " + test.n() + "x" + test.m());
        System.out.println("  Transposed: " + transposed.n() + "x" + transposed.m());
        System.out.println("  Transposed element (0,2): " + transposed.get(0, 2).re() + "+" + transposed.get(0, 2).im() + "i");
        System.out.println();
    }
}