package Engine;

import static Engine.Complex.*;

public class MatrixPerformanceTest {
    
    public static void main(String[] args) {
        System.out.println("=== Matrix Performance Test ===\n");
        
        // Test CPU matrix operations
        testCPUOperations();
        
        // Test matrix sizes and BLAS detection
        testMatrixSizes();
        
        // Test memory efficiency
        testMemoryEfficiency();
        
        System.out.println("\n=== Matrix Performance Test Completed ===");
    }
    
    private static void testCPUOperations() {
        System.out.println("1. CPU Matrix Operations:");
        
        long startTime = System.nanoTime();
        
        // Create test matrices
        Matrix a = new Matrix(100, 100);
        Matrix b = new Matrix(100, 100);
        
        // Fill with test data
        for (int i = 0; i < 100; i++) {
            for (int j = 0; j < 100; j++) {
                a.setComplex(i, j, new Complex(i + j, i - j));
                b.setComplex(i, j, new Complex(i * j + 1, i + j));
            }
        }
        
        long setupTime = System.nanoTime();
        
        // Test matrix multiplication
        Matrix result = a.multiply(b);
        
        long multiplyTime = System.nanoTime();
        
        // Test matrix addition
        Matrix sum = a.add(b);
        
        long addTime = System.nanoTime();
        
        // Test matrix scaling
        Complex scalar = new Complex(2.5f, -1.5f);
        Matrix scaled = a.scale(scalar);
        
        long scaleTime = System.nanoTime();
        
        // Test matrix transpose
        Matrix transposed = new Matrix(a);
        transposed.transpose();
        transposed.transpose(); // Transpose back
        
        long transposeTime = System.nanoTime();
        
        // Test matrix norm
        double norm = a.norm();
        
        long normTime = System.nanoTime();
        
        System.out.println("  Setup time: " + (setupTime - startTime) / 1_000_000 + " ms");
        System.out.println("  Multiplication time: " + (multiplyTime - setupTime) / 1_000_000 + " ms");
        System.out.println("  Addition time: " + (addTime - multiplyTime) / 1_000_000 + " ms");
        System.out.println("  Scaling time: " + (scaleTime - addTime) / 1_000_000 + " ms");
        System.out.println("  Transpose time: " + (transposeTime - scaleTime) / 1_000_000 + " ms");
        System.out.println("  Norm time: " + (normTime - transposeTime) / 1_000_000 + " ms");
        System.out.println("  Matrix norm: " + norm);
        System.out.println("  Result matrix size: " + result.n() + "x" + result.m());
        System.out.println();
    }
    
    private static void testMatrixSizes() {
        System.out.println("2. Matrix Size and BLAS Detection:");
        
        int[] sizes = {2, 4, 8, 16, 32, 64, 128, 256};
        
        for (int size : sizes) {
            Matrix m = new Matrix(size, size);
            
            long startTime = System.nanoTime();
            
            // Simple operation to test
            Complex element = m.get(0, 0);
            m.setComplex(0, 0, element);
            
            long endTime = System.nanoTime();
            
            System.out.println("  " + size + "x" + size + " matrix:");
            System.out.println("    BLAS enabled: " + m.isUsingBLAS());
            System.out.println("    Memory usage: " + m.getMemoryUsage() + " bytes");
            System.out.println("    Access time: " + (endTime - startTime) + " ns");
        }
        System.out.println();
    }
    
    private static void testMemoryEfficiency() {
        System.out.println("3. Memory Efficiency Test:");
        
        // Test different matrix configurations
        Matrix small = new Matrix(10, 10);
        Matrix medium = new Matrix(50, 50);
        Matrix large = new Matrix(100, 100);
        
        // Fill with data
        fillMatrix(small);
        fillMatrix(medium);
        fillMatrix(large);
        
        System.out.println("  Small (10x10):");
        System.out.println("    Memory: " + small.getMemoryUsage() + " bytes");
        System.out.println("    Per element: " + (small.getMemoryUsage() / 100.0) + " bytes");
        
        System.out.println("  Medium (50x50):");
        System.out.println("    Memory: " + medium.getMemoryUsage() + " bytes");
        System.out.println("    Per element: " + (medium.getMemoryUsage() / 2500.0) + " bytes");
        
        System.out.println("  Large (100x100):");
        System.out.println("    Memory: " + large.getMemoryUsage() + " bytes");
        System.out.println("    Per element: " + (large.getMemoryUsage() / 10000.0) + " bytes");
        
        // Test memory efficiency with ComplexArray
        System.out.println("  ComplexArray efficiency:");
        ComplexArray smallArray = new ComplexArray(100);
        ComplexArray mediumArray = new ComplexArray(2500);
        ComplexArray largeArray = new ComplexArray(10000);
        
        System.out.println("    Small array: " + smallArray.getMemoryUsage() + " bytes");
        System.out.println("    Medium array: " + mediumArray.getMemoryUsage() + " bytes");
        System.out.println("    Large array: " + largeArray.getMemoryUsage() + " bytes");
        System.out.println("    Per element (large): " + (largeArray.getMemoryUsage() / 10000.0) + " bytes");
        System.out.println();
    }
    
    private static void fillMatrix(Matrix m) {
        for (int i = 0; i < m.n(); i++) {
            for (int j = 0; j < m.m(); j++) {
                m.setComplex(i, j, new Complex(i + j, i - j));
            }
        }
    }
}