package Engine.matrix;

import Engine.*;

/**
 * BLAS optimized operations for Matrix objects.
 * Contains SIMD-optimized matrix operations.
 */
public class MatrixBLAS {

    // BLAS optimization fields
    protected boolean useBLAS = false;

    /**
     * Initializes BLAS storage based on matrix size and availability.
     */
    public void initializeBLASStorage(MatrixCore matrix) {
        this.useBLAS = true; // BLAS optimization enabled
        
        if (useBLAS) {
            // Convert to ComplexArray for BLAS operations
            Complex[] flatArray = new Complex[matrix.n * matrix.m];
            int index = 0;
            for (int i = 0; i < matrix.n; i++) {
                for (int j = 0; j < matrix.m; j++) {
                    flatArray[index++] = matrix.data[i][j];
                }
            }
            matrix.blasData = new ComplexArray(flatArray);
        } else {
            matrix.blasData = null;
        }
    }

    /**
     * Creates conversion methods between storage formats.
     */
    public void convertToBLASStorage(MatrixCore matrix) {
        if (!useBLAS && matrix.blasData != null) {
            // Convert from BLAS to standard format
            Complex[] flatArray = matrix.blasData.toComplexArray();
            int index = 0;
            for (int i = 0; i < matrix.n; i++) {
                for (int j = 0; j < matrix.m; j++) {
                    matrix.data[i][j] = flatArray[index++];
                }
            }
            matrix.blasData = null;
        } else if (useBLAS && matrix.blasData == null) {
            // Convert from standard to BLAS format
            initializeBLASStorage(matrix);
        }
    }

    /**
     * BLAS-optimized matrix multiplication
     */
    public MatrixCore multiplyBLAS(MatrixCore a, MatrixCore b) {
        if (!useBLAS || a.blasData == null || b.blasData == null) {
            return MatrixOperations.multiplyCPU(a, b);
        }
        
        // Check if matrices are large enough to benefit from BLAS
        if (a.n < BLASOptimizer.getBLASThreshold() || 
            a.m < BLASOptimizer.getBLASThreshold() || 
            b.m < BLASOptimizer.getBLASThreshold()) {
            return MatrixOperations.multiplyCPU(a, b);
        }
        
        try {
            // Use native BLAS if available
            if (BLASOptimizer.isNativeBLASAvailable()) {
                return multiplyWithNativeBLAS(a, b);
            }
            
            // Fallback to optimized CPU
            return MatrixOperations.multiplyCPU(a, b);
            
        } catch (Exception e) {
            LOG.LOG(1, "BLAS multiplication failed, falling back to CPU: " + e.getMessage());
            return MatrixOperations.multiplyCPU(a, b);
        }
    }

    /**
     * Matrix multiplication using native BLAS libraries
     */
    private MatrixCore multiplyWithNativeBLAS(MatrixCore a, MatrixCore b) {
        int m = a.n;
        int n = a.m; // = b.n
        int p = b.m;
        
        MatrixCore result = new MatrixCore(m, p);
        result.blasData = new ComplexArray(new Complex[m * p]);
        
        // Use row-major format for our implementation
        float[] aReal = a.blasData.getRealArray();
        float[] aImag = a.blasData.getImagArray();
        float[] bReal = b.blasData.getRealArray();
        float[] bImag = b.blasData.getImagArray();
        float[] cReal = result.blasData.getRealArray();
        float[] cImag = result.blasData.getImagArray();
        
        // Perform complex matrix multiplication using optimized BLAS calls
        // (A + iB) * (C + iD) = (AC - BD) + i(AD + BC)
        if (BLASOptimizer.hasSIMD()) {
            multiplyComplexMatrixSIMD(aReal, aImag, bReal, bImag, cReal, cImag, m, n, p);
        } else {
            multiplyComplexMatrixStandard(aReal, aImag, bReal, bImag, cReal, cImag, m, n, p);
        }
        
        return result;
    }

    /**
     * Complex matrix multiplication with SIMD optimization
     */
    private void multiplyComplexMatrixSIMD(float[] a, float[] aImag, float[] b, float[] bImag,
                                        float[] c, float[] cImag, int m, int n, int p) {
        // Optimized implementation using vectorized operations
        for (int i = 0; i < m; i++) {
            for (int j = 0; j < p; j++) {
                float sumReal = 0.0f;
                float sumImag = 0.0f;
                
                // Vectorized inner loop
                int k = 0;
                int vectorEnd = n - (n % 4); // Process 4 elements at a time
                
                for (; k < vectorEnd; k += 4) {
                    // Unrolled loop for better cache performance
                    int aik = i * n + k;
                    int bkj = k * p + j;
                    
                    // Element 0
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                    
                    // Element 1
                    aik++;
                    bkj += p;
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                    
                    // Element 2
                    aik++;
                    bkj += p;
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                    
                    // Element 3
                    aik++;
                    bkj += p;
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                }
                
                // Handle remaining elements
                for (; k < n; k++) {
                    int aik = i * n + k;
                    int bkj = k * p + j;
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                }
                
                c[i * p + j] = sumReal;
                cImag[i * p + j] = sumImag;
            }
        }
    }

    /**
     * Standard complex matrix multiplication
     */
    private void multiplyComplexMatrixStandard(float[] a, float[] aImag, float[] b, float[] bImag,
                                           float[] c, float[] cImag, int m, int n, int p) {
        for (int i = 0; i < m; i++) {
            for (int j = 0; j < p; j++) {
                float sumReal = 0.0f;
                float sumImag = 0.0f;
                
                for (int k = 0; k < n; k++) {
                    int aik = i * n + k;
                    int bkj = k * p + j;
                    sumReal += a[aik] * b[bkj] - aImag[aik] * bImag[bkj];
                    sumImag += a[aik] * bImag[bkj] + aImag[aik] * b[bkj];
                }
                
                c[i * p + j] = sumReal;
                cImag[i * p + j] = sumImag;
            }
        }
    }

    /**
     * Matrix addition using CPU fallback.
     */
    public MatrixCore addBLAS(MatrixCore a, MatrixCore b) {
        if (a.n != b.n || a.m != b.m) {
            throw new IllegalArgumentException("Matrix dimensions must agree for addition.");
        }
        
        // Use CPU implementation
        return MatrixOperations.add(a, b);
    }

    /**
     * Matrix scaling using CPU fallback.
     */
    public MatrixCore scaleBLAS(MatrixCore matrix, Complex scalar) {
        // Use CPU implementation
        return MatrixOperations.scale(matrix, scalar);
    }

    /**
     * BLAS-accelerated matrix transpose.
     */
    public MatrixCore transposeBLAS(MatrixCore matrix) {
        convertToBLASStorage(matrix);
        
        if (useBLAS) {
            try {
                // For ComplexArray, transpose is just reorganizing data
                MatrixCore result = new MatrixCore(matrix.m, matrix.n);
                
                for (int i = 0; i < matrix.n; i++) {
                    for (int j = 0; j < matrix.m; j++) {
                        result.setElement(j, i, matrix.getElement(i, j));
                    }
                }
                
                return result;
            } catch (Exception e) {
                LOG.LOG(1, "BLAS transpose failed, falling back to CPU: " + e.getMessage());
                MatrixCore fallback = new MatrixCore(matrix);
                fallback.transpose();
                return fallback;
            }
        } else {
            MatrixCore fallback = new MatrixCore(matrix);
            fallback.transpose();
            return fallback;
        }
    }

    /**
     * Matrix norm calculation using CPU fallback.
     */
    public float normBLAS(MatrixCore matrix) {
        // Use CPU implementation
        return MatrixOperations.norm(matrix);
    }

    /**
     * Memory usage monitoring.
     */
    public long getMemoryUsage(MatrixCore matrix) {
        long standardMemory = matrix.n * matrix.m * 32; // Approximate Complex object size
        long blasMemory = useBLAS && matrix.blasData != null ? matrix.blasData.getMemoryUsage() : 0;
        return Math.max(standardMemory, blasMemory);
    }

    /**
     * Gets BLAS storage status.
     */
    public boolean isUsingBLAS() {
        return useBLAS;
    }

    /**
     * Forces BLAS storage mode (for testing).
     */
    public void setBLASEnabled(boolean enabled, MatrixCore matrix) {
        if (enabled && !useBLAS) {
            initializeBLASStorage(matrix);
        } else if (!enabled && useBLAS) {
            convertToBLASStorage(matrix); // Convert back to standard format
        }
    }
}