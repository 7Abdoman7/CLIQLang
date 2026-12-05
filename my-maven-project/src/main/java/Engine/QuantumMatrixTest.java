package Engine;

import static Engine.Complex.*;
import static Engine.QuantumMatrixOptimizer.*;

public class QuantumMatrixTest {
    
    public static void main(String[] args) {
        System.out.println("=== Quantum Matrix Optimization Test ===\n");
        
        // Test quantum gate creation
        testQuantumGates();
        
        // Test matrix type detection
        testMatrixTypeDetection();
        
        // Test optimized multiplication
        testOptimizedMultiplication();
        
        // Test performance comparison
        testPerformanceComparison();
        
        System.out.println("\n=== Quantum Matrix Optimization Test Completed ===");
    }
    
    private static void testQuantumGates() {
        System.out.println("1. Quantum Gate Creation:");
        
        // Test Pauli gates
        Matrix pauliX = QuantumMatrixOptimizer.QuantumGates.pauliX();
        Matrix pauliY = QuantumMatrixOptimizer.QuantumGates.pauliY();
        Matrix pauliZ = QuantumMatrixOptimizer.QuantumGates.pauliZ();
        
        System.out.println("  Pauli-X gate:");
        printMatrix(pauliX);
        
        System.out.println("  Pauli-Y gate:");
        printMatrix(pauliY);
        
        System.out.println("  Pauli-Z gate:");
        printMatrix(pauliZ);
        
        // Test Hadamard gate
        Matrix hadamard = QuantumMatrixOptimizer.QuantumGates.hadamard();
        System.out.println("  Hadamard gate:");
        printMatrix(hadamard);
        
        // Test phase gate
        Matrix phase = QuantumMatrixOptimizer.QuantumGates.phase(3.14159265f / 4);
        System.out.println("  Phase gate (π/4):");
        printMatrix(phase);
        
        // Test CNOT gate
        Matrix cnot = QuantumMatrixOptimizer.QuantumGates.cnot();
        System.out.println("  CNOT gate:");
        printMatrix(cnot);
        
        System.out.println();
    }
    
    private static void testMatrixTypeDetection() {
        System.out.println("2. Matrix Type Detection:");
        
        // Test 2x2 matrices
        Matrix twoByTwo = QuantumMatrixOptimizer.QuantumGates.pauliX();
        System.out.println("  2x2 matrix type: " + detectMatrixType(twoByTwo));
        
        // Test diagonal matrices
        Matrix diagonal = new Matrix(3, 3);
        diagonal.setComplex(0, 0, new Complex(1, 0));
        diagonal.setComplex(1, 1, new Complex(2, 0));
        diagonal.setComplex(2, 2, new Complex(3, 0));
        System.out.println("  Diagonal matrix type: " + detectMatrixType(diagonal));
        
        // Test sparse matrices
        Matrix sparse = new Matrix(4, 4);
        sparse.setComplex(0, 0, new Complex(1, 0));
        sparse.setComplex(1, 1, new Complex(1, 0));
        sparse.setComplex(2, 2, new Complex(1, 0));
        System.out.println("  Sparse matrix type: " + detectMatrixType(sparse));
        
        // Test general matrices
        Matrix general = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                general.setComplex(i, j, new Complex(i + j, i - j));
            }
        }
        System.out.println("  General matrix type: " + detectMatrixType(general));
        
        System.out.println();
    }
    
    private static void testOptimizedMultiplication() {
        System.out.println("3. Optimized Matrix Multiplication:");
        
        // Test 2x2 multiplication
        Matrix a = QuantumMatrixOptimizer.QuantumGates.pauliX();
        Matrix b = QuantumMatrixOptimizer.QuantumGates.hadamard();
        
        long startTime = System.nanoTime();
        Matrix result2x2 = quantumMultiply(a, b);
        long optimizedTime = System.nanoTime();
        
        Matrix standardResult = a.multiply(b);
        long standardTime = System.nanoTime();
        
        System.out.println("  2x2 multiplication:");
        System.out.println("    Optimized time: " + (optimizedTime - startTime) + " ns");
        System.out.println("    Standard time: " + (standardTime - optimizedTime) + " ns");
        System.out.println("    Results match: " + matricesEqual(result2x2, standardResult, 1e-12));
        
        // Test diagonal multiplication
        Matrix diagonal = new Matrix(3, 3);
        diagonal.setComplex(0, 0, new Complex(2, 0));
        diagonal.setComplex(1, 1, new Complex(3, 0));
        diagonal.setComplex(2, 2, new Complex(4, 0));
        
        Matrix general = new Matrix(3, 3);
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                general.setComplex(i, j, new Complex(i + j + 1, 0));
            }
        }
        
        startTime = System.nanoTime();
        Matrix resultDiag = quantumMultiply(diagonal, general);
        optimizedTime = System.nanoTime();
        
        Matrix standardDiag = diagonal.multiply(general);
        standardTime = System.nanoTime();
        
        System.out.println("  Diagonal multiplication:");
        System.out.println("    Optimized time: " + (optimizedTime - startTime) + " ns");
        System.out.println("    Standard time: " + (standardTime - optimizedTime) + " ns");
        System.out.println("    Results match: " + matricesEqual(resultDiag, standardDiag, 1e-12));
        
        System.out.println();
    }
    
    private static void testPerformanceComparison() {
        System.out.println("4. Performance Comparison:");
        
        // Test with larger matrices
        int size = 50;
        Matrix largeA = new Matrix(size, size);
        Matrix largeB = new Matrix(size, size);
        
        // Fill with random data
        for (int i = 0; i < size; i++) {
            for (int j = 0; j < size; j++) {
                largeA.setComplex(i, j, new Complex((float)Math.random(), (float)Math.random()));
                largeB.setComplex(i, j, new Complex((float)Math.random(), (float)Math.random()));
            }
        }
        
        // Standard multiplication
        long startTime = System.nanoTime();
        Matrix standardResult = largeA.multiply(largeB);
        long standardTime = System.nanoTime();
        
        // Optimized multiplication
        startTime = System.nanoTime();
        Matrix optimizedResult = quantumMultiply(largeA, largeB);
        long optimizedTime = System.nanoTime();
        
        System.out.println("  " + size + "x" + size + " matrix multiplication:");
        System.out.println("    Standard time: " + (standardTime - startTime) / 1_000_000 + " ms");
        System.out.println("    Optimized time: " + (optimizedTime - startTime) / 1_000_000 + " ms");
        System.out.println("    Speedup: " + String.format("%.2f", (double)(standardTime - startTime) / (optimizedTime - startTime)) + "x");
        System.out.println("    Results match: " + matricesEqual(standardResult, optimizedResult, 1e-10));
        
        // Test memory usage
        System.out.println("  Memory usage:");
        System.out.println("    Standard matrix: " + standardResult.getMemoryUsage() + " bytes");
        System.out.println("    Optimized matrix: " + optimizedResult.getMemoryUsage() + " bytes");
        
        System.out.println();
    }
    
    private static void printMatrix(Matrix m) {
        for (int i = 0; i < m.n(); i++) {
            System.out.print("    [");
            for (int j = 0; j < m.m(); j++) {
                Complex element = m.get(i, j);
                String real = String.format("%6.3f", element.re());
                String imag = String.format("%6.3f", element.im());
                System.out.print(real + (element.im() >= 0 ? "+" : "") + imag + "i");
                if (j < m.m() - 1) System.out.print(", ");
            }
            System.out.println("]");
        }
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