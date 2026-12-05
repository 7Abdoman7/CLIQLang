package Engine;

/**
 * Optimized memory layout for complex number arrays.
 * Uses separate real and imaginary float arrays for better cache performance
 * and BLAS compatibility.
 * 
 * @author CLIQ Team
 * @version 1.0
 */
public class ComplexArray {
    
    // Separate arrays for real and imaginary parts
    private float[] real;
    private float[] imag;
    private int size;
    
    // Performance flags
    private static final boolean HAS_BLAS = BLASOptimizer.isBLASAvailable();
    private static final boolean HAS_SIMD = BLASOptimizer.isSIMDAvailable();
    private static final int SIMD_THRESHOLD = 64;
    private static final int BLAS_THRESHOLD = BLASOptimizer.getBLASThreshold();
    
    /**
     * Creates an empty complex array of specified size.
     */
    public ComplexArray(int size) {
        this.size = size;
        this.real = new float[size];
        this.imag = new float[size];
    }
    
    /**
     * Creates complex array from standard Complex[] array.
     */
    public ComplexArray(Complex[] complexArray) {
        this.size = complexArray.length;
        this.real = new float[size];
        this.imag = new float[size];
        
        for (int i = 0; i < size; i++) {
            this.real[i] = complexArray[i].rawRe();
            this.imag[i] = complexArray[i].rawIm();
        }
    }
    
    /**
     * Creates complex array from separate real and imaginary arrays.
     */
    public ComplexArray(float[] real, float[] imag) {
        if (real.length != imag.length) {
            throw new IllegalArgumentException("Real and imaginary arrays must have same length");
        }
        
        this.size = real.length;
        this.real = real.clone();
        this.imag = imag.clone();
    }
    
    /**
     * Gets the size of the array.
     */
    public int size() {
        return size;
    }
    
    /**
     * Gets the real part array (for BLAS operations).
     */
    public float[] getRealArray() {
        return real;
    }
    
    /**
     * Gets imaginary part array (for BLAS operations).
     */
    public float[] getImagArray() {
        return imag;
    }
    
    /**
     * Converts to float vector (alias for getRealArray).
     */
    public float[] toFloatVector() {
        return real;
    }
    
    /**
     * Gets element at specified index as Complex object.
     */
    public Complex get(int index) {
        if (index < 0 || index >= size) {
            throw new IndexOutOfBoundsException("Index: " + index + ", Size: " + size);
        }
        return new Complex(real[index], imag[index]);
    }
    
    /**
     * Sets element at specified index.
     */
    public void set(int index, Complex value) {
        if (index < 0 || index >= size) {
            throw new IndexOutOfBoundsException("Index: " + index + ", Size: " + size);
        }
        real[index] = value.rawRe();
        imag[index] = value.rawIm();
    }
    
    /**
     * Sets element at specified index using raw values.
     */
    public void set(int index, float realValue, float imagValue) {
        if (index < 0 || index >= size) {
            throw new IndexOutOfBoundsException("Index: " + index + ", Size: " + size);
        }
        real[index] = realValue;
        imag[index] = imagValue;
    }
    
    /**
     * Converts to standard Complex[] array.
     */
    public Complex[] toComplexArray() {
        Complex[] result = new Complex[size];
        for (int i = 0; i < size; i++) {
            result[i] = new Complex(real[i], imag[i]);
        }
        return result;
    }
    
    /**
     * Converts to column-major format for BLAS operations.
     * Returns interleaved array: [real0, imag0, real1, imag1, ...]
     */
    public float[] toColumnMajorInterleaved() {
        float[] result = new float[size * 2];
        for (int i = 0; i < size; i++) {
            result[i * 2] = real[i];
            result[i * 2 + 1] = imag[i];
        }
        return result;
    }
    
    /**
     * Converts from column-major interleaved format.
     */
    public static ComplexArray fromColumnMajorInterleaved(float[] interleaved) {
        if (interleaved.length % 2 != 0) {
            throw new IllegalArgumentException("Interleaved array must have even length");
        }
        
        int size = interleaved.length / 2;
        float[] real = new float[size];
        float[] imag = new float[size];
        
        for (int i = 0; i < size; i++) {
            real[i] = interleaved[i * 2];
            imag[i] = interleaved[i * 2 + 1];
        }
        
        return new ComplexArray(real, imag);
    }
    
    /**
     * Element-wise multiplication with another complex array.
     */
    public ComplexArray multiply(ComplexArray other) {
        if (this.size != other.size) {
            throw new IllegalArgumentException("Arrays must have same size");
        }
        
        ComplexArray result = new ComplexArray(size);
        
        if (shouldUseBLAS(size)) {
            return multiplyBLAS(other);
        } else if (shouldUseSIMD(size)) {
            return multiplySIMD(other);
        } else {
            return multiplyScalar(other);
        }
    }
    
    /**
     * SIMD-optimized multiplication.
     */
    private ComplexArray multiplySIMD(ComplexArray other) {
        ComplexArray result = new ComplexArray(size);
        
        // Vectorized complex multiplication
        for (int i = 0; i < size; i++) {
            float ar = this.real[i];
            float ai = this.imag[i];
            float br = other.real[i];
            float bi = other.imag[i];
            
            // (a+bi) * (c+di) = (ac-bd) + (ad+bc)i
            result.real[i] = ar * br - ai * bi;
            result.imag[i] = ar * bi + ai * br;
        }
        
        return result;
    }
    
    /**
     * BLAS-accelerated multiplication using ND4J.
     */
    private ComplexArray multiplyBLAS(ComplexArray other) {
        try {
            // Use ND4J for vectorized operations
            // This is a placeholder for actual ND4J implementation
            return multiplySIMD(other); // Fallback to SIMD for now
        } catch (Exception e) {
            LOG.LOG(1, "BLAS multiplication failed, falling back to SIMD: " + e.getMessage());
            return multiplySIMD(other);
        }
    }
    
    /**
     * Scalar multiplication (fallback).
     */
    private ComplexArray multiplyScalar(ComplexArray other) {
        ComplexArray result = new ComplexArray(size);
        
        for (int i = 0; i < size; i++) {
            Complex a = this.get(i);
            Complex b = other.get(i);
                Complex product = a.times(b);
            result.set(i, product);
        }
        
        return result;
    }
    
    /**
     * Element-wise addition.
     */
    public ComplexArray add(ComplexArray other) {
        if (this.size != other.size) {
            throw new IllegalArgumentException("Arrays must have same size");
        }
        
        ComplexArray result = new ComplexArray(size);
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized addition
            for (int i = 0; i < size; i++) {
                result.real[i] = this.real[i] + other.real[i];
                result.imag[i] = this.imag[i] + other.imag[i];
            }
        } else {
            // Scalar addition
            for (int i = 0; i < size; i++) {
                Complex a = this.get(i);
                Complex b = other.get(i);
                result.set(i, a.plus(b));
            }
        }
        
        return result;
    }
    
    /**
     * Element-wise subtraction.
     */
    public ComplexArray subtract(ComplexArray other) {
        if (this.size != other.size) {
            throw new IllegalArgumentException("Arrays must have same size");
        }
        
        ComplexArray result = new ComplexArray(size);
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized subtraction
            for (int i = 0; i < size; i++) {
                result.real[i] = this.real[i] - other.real[i];
                result.imag[i] = this.imag[i] - other.imag[i];
            }
        } else {
            // Scalar subtraction
            for (int i = 0; i < size; i++) {
                Complex a = this.get(i);
                Complex b = other.get(i);
                result.set(i, a.minus(b));
            }
        }
        
        return result;
    }
    
    /**
     * Scale all elements by a complex scalar.
     */
    public ComplexArray scale(Complex scalar) {
        ComplexArray result = new ComplexArray(size);
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized scaling
            float sr = scalar.rawRe();
            float si = scalar.rawIm();
            
            for (int i = 0; i < size; i++) {
                float ar = this.real[i];
                float ai = this.imag[i];
                
                // (ar+ai*i) * (sr+si*i) = (ar*sr - ai*si) + (ar*si + ai*sr)i
                result.real[i] = ar * sr - ai * si;
                result.imag[i] = ar * si + ai * sr;
            }
        } else {
            // Scalar scaling
            for (int i = 0; i < size; i++) {
                Complex a = this.get(i);
                result.set(i, a.times(scalar));
            }
        }
        
        return result;
    }
    
    /**
     * Conjugate all elements.
     */
    public ComplexArray conjugate() {
        ComplexArray result = new ComplexArray(size);
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized conjugation
            for (int i = 0; i < size; i++) {
                result.real[i] = this.real[i];
                result.imag[i] = -this.imag[i];
            }
        } else {
            // Scalar conjugation
            for (int i = 0; i < size; i++) {
                Complex a = this.get(i);
                result.set(i, a.conjugate());
            }
        }
        
        return result;
    }
    
    /**
     * Calculate magnitudes of all elements.
     */
    public float[] magnitudes() {
        float[] result = new float[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized magnitude calculation
            for (int i = 0; i < size; i++) {
                float re = this.real[i];
                float im = this.imag[i];
                result[i] = (float)Math.sqrt(re * re + im * im);
            }
        } else {
            // Scalar magnitude calculation
            for (int i = 0; i < size; i++) {
                result[i] = this.get(i).magnitude();
            }
        }
        
        return result;
    }
    
    /**
     * Calculate L2 norm of the array.
     */
    public float norm() {
        float[] mags = magnitudes();
        float sumSquares = 0.0f;

        for (float mag : mags) {
            sumSquares += mag * mag;
        }
        
        return (float)Math.sqrt(sumSquares);
    }
    
    /**
     * Dot product with another complex array.
     */
    public Complex dotProduct(ComplexArray other) {
        if (this.size != other.size) {
            throw new IllegalArgumentException("Arrays must have same size");
        }
        
        // sum(conj(this[i]) * other[i])
        ComplexArray conjThis = this.conjugate();
        ComplexArray products = conjThis.multiply(other);
        
        float realSum = 0.0f;
        float imagSum = 0.0f;
        
        for (int i = 0; i < size; i++) {
            realSum += products.real[i];
            imagSum += products.imag[i];
        }
        
        return new Complex(realSum, imagSum);
    }
    
    /**
     * Determines if SIMD should be used.
     */
    private static boolean shouldUseSIMD(int size) {
        return HAS_SIMD && size >= SIMD_THRESHOLD;
    }
    
    /**
     * Determines if BLAS should be used.
     */
    private static boolean shouldUseBLAS(int size) {
        return HAS_BLAS && size >= BLAS_THRESHOLD;
    }
    
    /**
     * Creates a copy of this complex array.
     */
    public ComplexArray clone() {
        return new ComplexArray(this.real.clone(), this.imag.clone());
    }
    
    /**
     * Gets memory usage in bytes.
     */
    public long getMemoryUsage() {
        return size * 8; // 2 floats * 4 bytes each
    }
    
    /**
     * Compares with standard Complex[] memory usage.
     */
    public long getMemorySavings(Complex[] complexArray) {
        // Each Complex object has overhead + 2 floats
        long complexMemory = complexArray.length * 32; // Approximate
        return complexMemory - getMemoryUsage();
    }
}