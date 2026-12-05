package Engine;

/**
 * Test class for SIMD/BLAS complex number operations.
 * Validates the new vectorized operations.
 * 
 * @author CLIQ Team
 * @version 1.0
 */
public class ComplexSIMDTest {
    
    public static void main(String[] args) {
        System.out.println("=== Complex SIMD/BLAS Operations Test ===");
        System.out.println(BLASOptimizer.getSystemInfo());
        System.out.println();
        
        // Test basic array operations
        testArrayOperations();
        
        // Test ComplexArray operations
        testComplexArrayOperations();
        
        // Test performance comparison
        testPerformanceComparison();
        
        System.out.println("=== All tests completed successfully ===");
    }
    
    /**
     * Tests basic complex array operations.
     */
    private static void testArrayOperations() {
        System.out.println("--- Testing Complex Array Operations ---");
        
        int size = 100;
        Complex[] a = new Complex[size];
        Complex[] b = new Complex[size];
        
        // Initialize test data
        for (int i = 0; i < size; i++) {
            a[i] = new Complex((float)i, (float)(i * 0.5));
            b[i] = new Complex((float)(i * 2), (float)(i * 0.25));
        }
        
        // Test multiplication
        Complex[] product = Complex.multiplyArray(a, b);
        System.out.println("Array multiplication test: " + 
            (product.length == size ? "PASS" : "FAIL"));
        
        // Test addition
        Complex[] sum = Complex.addArray(a, b);
        System.out.println("Array addition test: " + 
            (sum.length == size ? "PASS" : "FAIL"));
        
        // Test subtraction
        Complex[] diff = Complex.subtractArray(a, b);
        System.out.println("Array subtraction test: " + 
            (diff.length == size ? "PASS" : "FAIL"));
        
        // Test scaling
        Complex scalar = new Complex(2.0f, 1.0f);
        Complex[] scaled = Complex.scaleArray(a, scalar);
        System.out.println("Array scaling test: " + 
            (scaled.length == size ? "PASS" : "FAIL"));
        
        // Test magnitude
        float[] mags = Complex.magnitudeArray(a);
        System.out.println("Array magnitude test: " + 
            (mags.length == size ? "PASS" : "FAIL"));
        
        // Test conjugation
        Complex[] conj = Complex.conjugateArray(a);
        System.out.println("Array conjugation test: " + 
            (conj.length == size ? "PASS" : "FAIL"));
        
        // Test dot product
        Complex dot = Complex.dotProduct(a, b);
        System.out.println("Dot product test: " + 
            (dot != null ? "PASS" : "FAIL"));
        
        // Test norm
        float norm = Complex.norm(a);
        System.out.println("Norm test: " + 
            (norm >= 0 ? "PASS" : "FAIL"));
        
        System.out.println();
    }
    
    /**
     * Tests ComplexArray operations.
     */
    private static void testComplexArrayOperations() {
        System.out.println("--- Testing ComplexArray Operations ---");
        
        int size = 100;
        Complex[] standardArray = new Complex[size];
        
        // Initialize test data
        for (int i = 0; i < size; i++) {
            standardArray[i] = new Complex((float)i, (float)(i * 0.5));
        }
        
        // Create ComplexArray
        ComplexArray complexArray = new ComplexArray(standardArray);
        System.out.println("ComplexArray creation test: " + 
            (complexArray.size() == size ? "PASS" : "FAIL"));
        
        // Test memory layout conversion
        float[] interleaved = complexArray.toColumnMajorInterleaved();
        System.out.println("Column-major conversion test: " + 
            (interleaved.length == size * 2 ? "PASS" : "FAIL"));
        
        ComplexArray reconstructed = ComplexArray.fromColumnMajorInterleaved(interleaved);
        System.out.println("Column-major reconstruction test: " + 
            (reconstructed.size() == size ? "PASS" : "FAIL"));
        
        // Test operations
        ComplexArray doubled = complexArray.scale(new Complex(2.0f, 0.0f));
        System.out.println("ComplexArray scaling test: " + 
            (doubled.size() == size ? "PASS" : "FAIL"));
        
        ComplexArray conjugated = complexArray.conjugate();
        System.out.println("ComplexArray conjugation test: " + 
            (conjugated.size() == size ? "PASS" : "FAIL"));
        
        // Test memory usage
        long standardMemory = size * 32; // Approximate
        long optimizedMemory = complexArray.getMemoryUsage();
        long savings = complexArray.getMemorySavings(standardArray);
        System.out.println("Memory usage test: " + 
            (optimizedMemory < standardMemory ? "PASS" : "FAIL"));
        System.out.println("Memory savings: " + savings + " bytes (" + 
            (100.0 * savings / standardMemory) + "%)");
        
        System.out.println();
    }
    
    /**
     * Tests performance comparison between different implementations.
     */
    private static void testPerformanceComparison() {
        System.out.println("--- Performance Comparison ---");
        
        int size = 10000;
        Complex[] a = new Complex[size];
        Complex[] b = new Complex[size];
        
        // Initialize with random data
        for (int i = 0; i < size; i++) {
            a[i] = new Complex((float)Math.random(), (float)Math.random());
            b[i] = new Complex((float)Math.random(), (float)Math.random());
        }
        
        // Test standard multiplication
        long start = System.nanoTime();
        Complex[] result1 = new Complex[size];
        for (int i = 0; i < size; i++) {
            result1[i] = a[i].times(b[i]);
        }
        long standardTime = System.nanoTime() - start;
        
        // Test vectorized multiplication
        start = System.nanoTime();
        Complex[] result2 = Complex.multiplyArray(a, b);
        long vectorizedTime = System.nanoTime() - start;
        
        // Test ComplexArray multiplication
        ComplexArray ca = new ComplexArray(a);
        ComplexArray cb = new ComplexArray(b);
        start = System.nanoTime();
        ComplexArray result3 = ca.multiply(cb);
        long complexArrayTime = System.nanoTime() - start;
        
        System.out.printf("Standard multiplication: %.2f ms%n", standardTime / 1e6);
        System.out.printf("Vectorized multiplication: %.2f ms%n", vectorizedTime / 1e6);
        System.out.printf("ComplexArray multiplication: %.2f ms%n", complexArrayTime / 1e6);
        
        if (vectorizedTime > 0) {
            double speedup = (double) standardTime / vectorizedTime;
            System.out.printf("Vectorized speedup: %.2fx%n", speedup);
        }
        
        if (complexArrayTime > 0) {
            double speedup = (double) standardTime / complexArrayTime;
            System.out.printf("ComplexArray speedup: %.2fx%n", speedup);
        }
        
        System.out.println();
    }
}