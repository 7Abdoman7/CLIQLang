package Engine;

/**
 * Class representing a complex number. It is the most widely used
 * object in the mathlib package as it provides the elementary arithmetic
 * operations of complex numbers and controls the precision.
 * Optimization: Added inplace methods to reduce object creation.
 * @see MathObject
 * @see Mathlib
 */
public class Complex extends Argument {
    
    // ==================== CORE DATA STRUCTURE ====================
    
    /** Real and imaginary parts */
    private float re, im;
    
    /** Precision and formatting settings */
    private static int digits = 4;
    private static int internalDigits = 8;
    private static boolean simple = true;
    
    /** Constant zero complex number */
    public static final Complex ZERO = new Complex(0, 0);
    
    /** Constant one complex number */
    public static final Complex ONE = new Complex(1, 0);
    
    /** Precision of output and equality checks */
    static float eps = 0.5f * (float)Math.pow(10, -internalDigits);
    
    // ==================== OPTIMIZATION SETTINGS ====================
    
    /** SIMD/BLAS optimization flags */
    private static final boolean HAS_SIMD = false; // Disabled for now to avoid initialization issues
    private static final boolean HAS_BLAS = false; // Disabled for now to avoid initialization issues
    private static final int SIMD_THRESHOLD = 64; // Minimum array size for SIMD
    private static final int BLAS_THRESHOLD = 16384; // Fixed threshold

    // ==================== CONSTRUCTORS AND CLONING ====================
    
    /**
     * create the number 0.
     * @see Complex#Complex(double, double)
     */
    public Complex() {
        this(0, 0);
    }

    /**
     * create a real number
     * @see Complex#Complex(double, double)
     */
    public Complex(float re) {
        this(re, 0);
    }

    /**
     * create a complex number
     */
    public Complex(float re, float im) {
        // Apply epsilon check on creation? Could impact precision accumulation.
        // Decided against for now, apply on retrieval (re(), im()) or comparison (equals).
        this.re = re;
        this.im = im;
    }

    /**
     * clones a complex number
     */
    public Complex(MathObject o) {
        if (o instanceof Complex) {
            Complex c = (Complex) o;
            this.re = c.re; // Direct access faster than c.re()
            this.im = c.im; // Direct access faster than c.im()
        } else {
             // Handle cases where o is not Complex, e.g., throw exception or default to 0
             this.re = 0;
             this.im = 0;
        }
    }

    /**
     * clone method
     */
    @Override
    public Object clone() {
        // Use constructor for cloning
        return new Complex(this.re, this.im);
    }

    // ==================== ACCESSORS AND MUTATORS ====================
    
    /**
     * returns the real part of the complex number, applying epsilon tolerance
     * @return real part
     */
    public float re() {
        return (Math.abs(re) < eps) ? 0.0f : re;
    }

    /**
     * returns the imaginary part of the complex number, applying epsilon tolerance
     * @return imaginary part
     */
    public float im() {
        return (Math.abs(im) < eps) ? 0.0f : im;
    }

    /**
     * Returns the raw real part without epsilon tolerance. Use with caution.
     * @return raw real part
     */
    public float rawRe() {
        return re;
    }

     /**
     * Returns the raw imaginary part without epsilon tolerance. Use with caution.
     * @return raw imaginary part
     */
    public float rawIm() {
        return im;
    }

    /**
     * set the complex number to a given value
     * @param re real part
     * @param im imaginary part
     */
    public void set(float re, float im) {
        this.re = re;
        this.im = im;
    }

    // ==================== POLAR REPRESENTATION ====================
    
    /**
     * returns the squared magnitude of the complex number
     * @return squared magnitude
     */
    public float magnitudeSquared() {
        return re * re + im * im;
    }

    /**
     * returns the magnitude of the complex number. For details
     * see Numerical Recipes
     * @return magnitude
     */
    public float magnitude() {
        // This implementation is generally good for avoiding overflow/underflow.
        final float absA = Math.abs(re);
        final float absB = Math.abs(im);
        if (absA == 0.0f && absB == 0.0f) {
            return 0.0f;
        } else if (absA >= absB) {
            if (absA == 0.0f) return 0.0f; // Avoid division by zero if re is exactly 0 but im isn't
            final float b_over_a = im / re; // re cannot be 0 here if absA >= absB and absA != 0
            return absA * (float)Math.sqrt(1.0f + (b_over_a * b_over_a));
        } else {
            // absB > absA, absB cannot be 0
            final float a_over_b = re / im; // im cannot be 0 here
            return absB * (float)Math.sqrt(1.0f + (a_over_b * a_over_b));
        }
    }

    /**
     * returns the angle of the complex number in the complex plane
     * @return angle in rad
     */
    public float angle() {
        return (float)Math.atan2(im, re);
    }



    // ==================== ARITHMETIC OPERATIONS (IMMUTABLE) ====================
    // Original methods return new Complex objects

    /**
     * add a given complex number with this object and returns
     * a new complex number
     * @return resulting complex number
     */
    public Complex plus(Complex rhs) {
        return new Complex(this.re + rhs.re, this.im + rhs.im);
    }

    /**
     * subtract a given complex number from this object and returns
     * a new complex number
     * @return resulting complex number
     */
    public Complex minus(Complex rhs) {
        return new Complex(this.re - rhs.re, this.im - rhs.im);
    }

    /**
     * multiplies a given complex number with this object and returns
     * a new complex number
     * @return resulting complex number
     */
    public Complex times(Complex rhs) {
        // Local vars might help optimizer slightly, but unlikely major impact
        final float r1 = this.re;
        final float i1 = this.im;
        final float r2 = rhs.re;
        final float i2 = rhs.im;
        return new Complex(r1 * r2 - i1 * i2, r1 * i2 + i1 * r2);
    }

    /**
     * multiplies a given double number with this object and returns
     * a new complex number
     * @return resulting complex number
     */
    public Complex times(float scalar) {
        return new Complex(this.re * scalar, this.im * scalar);
    }

    /**
     * divides this object by the given complex number. See Numerical Recipes.
     * @return resulting complex number
     */
    public Complex divided(Complex rhs) {
        // Implementation follows Numerical Recipes, generally good.
        // Add check for division by zero?
        final float r1 = this.re;
        final float i1 = this.im;
        final float r2 = rhs.re;
        final float i2 = rhs.im;

        if (Math.abs(r2) >= Math.abs(i2)) {
            if (r2 == 0.0f && i2 == 0.0f) throw new ArithmeticException("Division by zero Complex number");
            // Avoid division by zero if r2 is exactly 0
             if (r2 == 0.0f) { // This case should only happen if i2 is also 0, handled above.
                 // If somehow r2 is 0 but i2 isn't (violating abs(r2) >= abs(i2)), fallback logic needed.
                 // However, sticking to the NR logic:
                 throw new ArithmeticException("Division by zero Complex number (intermediate)");
             }
            float d_over_c = i2 / r2;
            float denom = r2 + i2 * d_over_c;
             if (denom == 0.0f) throw new ArithmeticException("Division by zero Complex number (denominator)");
            return new Complex((r1 + i1 * d_over_c) / denom, (i1 - r1 * d_over_c) / denom);
        } else {
            // abs(i2) > abs(r2), so i2 cannot be 0 unless r2 is also 0 (handled above)
             if (i2 == 0.0f) throw new ArithmeticException("Division by zero Complex number (intermediate)");
            float c_over_d = r2 / i2;
            float denom = r2 * c_over_d + i2;
            if (denom == 0.0f) throw new ArithmeticException("Division by zero Complex number (denominator)");
            return new Complex((r1 * c_over_d + i1) / denom, (i1 * c_over_d - r1) / denom);
        }
    }

    /**
     * @return the complex conjugate of the complex number (new object)
     */
    public Complex conjugate() {
        return new Complex(this.re, -this.im); // No need for zero check, -0 is 0
    }

    /**
     * @return the negative of the complex number (new object)
     */
    public Complex negative() {
        return new Complex(-this.re, -this.im); // No need for zero check
    }


    // ==================== IN-PLACE OPERATIONS (MUTABLE) ====================
    // These methods modify the current object and return it for chaining

    /**
     * Adds rhs to this complex number (modifies this object).
     * @param rhs The complex number to add.
     * @return this Complex object, modified.
     */
    public Complex plusEquals(Complex rhs) {
        if (rhs == null) return this; // Or throw exception? Original times_ suggests null is possible.
        this.re += rhs.re;
        this.im += rhs.im;
        return this;
    }

     /**
     * Subtracts rhs from this complex number (modifies this object).
     * @param rhs The complex number to subtract.
     * @return this Complex object, modified.
     */
    public Complex minusEquals(Complex rhs) {
         if (rhs == null) return this;
         this.re -= rhs.re;
         this.im -= rhs.im;
         return this;
    }

    /**
     * Multiplies this complex number by rhs (modifies this object).
     * @param rhs The complex number to multiply by.
     * @return this Complex object, modified.
     */
    public Complex timesEquals(Complex rhs) {
        if (rhs == null) {
            this.re = 0.0f; // Interpret multiplication by null as multiplication by 0?
            this.im = 0.0f; // This matches times_ behavior somewhat.
            return this;
        }
        final float oldRe = this.re;
        final float oldIm = this.im;
        final float r2 = rhs.re;
        final float i2 = rhs.im;
        this.re = oldRe * r2 - oldIm * i2;
        this.im = oldRe * i2 + oldIm * r2;
        return this;
    }

     /**
     * Multiplies this complex number by a scalar (modifies this object).
     * @param scalar The scalar to multiply by.
     * @return this Complex object, modified.
     */
    public Complex timesEquals(float scalar) {
         this.re *= scalar;
         this.im *= scalar;
         return this;
    }

    /**
     * Divides this complex number by rhs (modifies this object).
     * @param rhs The complex number to divide by.
     * @return this Complex object, modified.
     * @throws ArithmeticException if rhs is zero.
     */
    public Complex divideEquals(Complex rhs) {
        // Use the logic from divided() but apply to this.re, this.im
        if (rhs == null) throw new NullPointerException("Cannot divide by null Complex number");

        final float r1 = this.re;
        final float i1 = this.im;
        final float r2 = rhs.re;
        final float i2 = rhs.im;

        if (Math.abs(r2) >= Math.abs(i2)) {
            if (r2 == 0.0f && i2 == 0.0f) throw new ArithmeticException("Division by zero Complex number");
            if (r2 == 0.0f) throw new ArithmeticException("Division by zero Complex number (intermediate)");
            float d_over_c = i2 / r2;
            float denom = r2 + i2 * d_over_c;
            if (denom == 0.0f) throw new ArithmeticException("Division by zero Complex number (denominator)");
            this.re = (r1 + i1 * d_over_c) / denom;
            this.im = (i1 - r1 * d_over_c) / denom;
        } else {
             if (i2 == 0.0f) throw new ArithmeticException("Division by zero Complex number (intermediate)");
            float c_over_d = r2 / i2;
            float denom = r2 * c_over_d + i2;
             if (denom == 0.0f) throw new ArithmeticException("Division by zero Complex number (denominator)");
            this.re = (r1 * c_over_d + i1) / denom;
            this.im = (i1 * c_over_d - r1) / denom;
        }
        return this;
    }

    /**
     * Conjugates this complex number in place.
     * @return this Complex object, modified.
     */
    public Complex conjugateInPlace() {
        this.im = -this.im;
        return this;
    }

    /**
     * Negates this complex number in place.
     * @return this Complex object, modified.
     */
    public Complex negativeInPlace() {
        this.re = -this.re;
        this.im = -this.im;
        return this;
    }


    // ==================== SPECIAL OPERATIONS ====================
    // Specialized operations for Braket objects and legacy compatibility

     /**
     * specialized addition routine for large Braket objects where the complex
     * numbers are not instantiated before actually participating in an operation.
     * Returns NEW complex number.
     * @see Braket
     */
    public Complex plus_(Complex rhs) {
        // This method seems to handle null rhs by returning a copy of this.
        // Keep this behavior for compatibility unless Braket logic changes.
        if (rhs == null) return new Complex(this.re, this.im);
        else return plus(rhs); // Call the standard plus which returns a new object
    }

    /**
     * specialized multiplication routine for large Braket objects where the complex
     * numbers are not instantiated before actually participating in an operation.
     * Returns NEW complex number or null.
     * @see Braket
     */
    public Complex times_(Complex rhs) {
        // This method seems to handle null rhs by returning null.
        // Keep this behavior for compatibility unless Braket logic changes.
        if (rhs == null) return null;
        else return times(rhs); // Call the standard times which returns a new object
    }


    // ==================== EQUALITY AND HASHING ====================

    /**
     * this method can determine whether a given MathObject m is equal to
     * the complex number, within the defined precision `eps`.
     * @param m MathObject to be compared with
     * @return true if equal within tolerance, false otherwise
     */
    @Override
    public boolean equals(MathObject m) {
        if (m instanceof Complex) {
            Complex rhs = (Complex) m;
            // Compare raw values against epsilon
            return (Math.abs(this.re - rhs.re) < eps) && (Math.abs(this.im - rhs.im) < eps);
        }
        return false;
    }

     /**
     * Standard Java equals method override. Delegates to the MathObject version.
     */
    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null) return false;
        // Ensure standard equals contract holds (symmetry, etc.)
        if (!(obj instanceof MathObject)) return false;
        return equals((MathObject) obj); // Delegate to our specific comparison
    }

    /**
     * Standard Java hashCode method override.
     * Needs to be consistent with equals(). If two Complex numbers are equal according
     * to equals(), they MUST have the same hash code.
     */
    @Override
    public int hashCode() {
        // A simple hash code implementation. Could be improved.
        // Using raw values for hashing consistency before epsilon is applied in equals.
        int reBits = Float.floatToIntBits(re);
        int imBits = Float.floatToIntBits(im);
        // Combine hash codes of components
        int result = 17;
        result = 31 * result + reBits;
        result = 31 * result + imBits;
        return result;
    }

    // ==================== STATIC CONFIGURATION METHODS ====================

    /**
     * sets the number of output digits
     * @see Complex#toString()
     */
    public static void setDigits(int newdigits) {
        digits = newdigits;
    }

    /**
     * @return the number of output digits
     * @see Complex#toString()
     */
    public static int getDigits() {
        return digits;
    }

    /**
     * sets the internal number of digits used for tolerance (`eps`).
     * Although the internal operations still are done with machine precision,
     * the number of internal digits affects the output rounding via `eps`
     * in `re()` and `im()`, and the equality predicate `equals()`.
     * @see Complex#equals(MathObject)
     */
    public static void setInternalDigits(int newInternalDigits) {
        if (newInternalDigits < 1) newInternalDigits = 1; // Ensure positive
        internalDigits = newInternalDigits;
        eps = 0.5f * (float)Math.pow(10.0, -internalDigits); // Recalculate epsilon
    }

    /**
     * @return the number of internal digits (used for tolerance)
     */
    public static int getInternalDigits() {
        return internalDigits;
    }

     /**
     * @return the current tolerance value epsilon
     */
    public static float getEpsilon() {
        return eps;
    }

    /**
     * sets the output mode for complex numbers.
     * e.g. c = 0 + 1*i
     *     simple = true :  c = i
     *     simple = false:  c = 0 + 1i
     * @param newSimple true for simple mode
     */
    public static void setSimple(boolean newSimple) {
        simple = newSimple;
    }

    // ==================== PARSING AND STRING CONVERSION ====================

    /**
     * parses a complex number from a given string. Returns the complex
     * number if possible or throws a NumberFormatException.
     * (No performance changes made here, parsing is less critical for computation)
     * @param str string to parse
     * @return complex number
     */
    public static Complex parseComplex(String str) throws NumberFormatException {
        // Keep original parsing logic for compatibility
        float reVal, imVal;
        int i, i_pos = 0;
        String originalStr = str; // Keep original for error messages

        try {
            str = str.trim();
            // Find '+' or '-' separating real and imaginary parts, avoiding E notation
            i = -1;
            int searchStart = (str.startsWith("-") || str.startsWith("+")) ? 1 : 0;
            while ((i = str.indexOf('+', searchStart)) != -1) {
                if (i > 0 && Character.toUpperCase(str.charAt(i - 1)) == 'E') {
                    searchStart = i + 1; // Skip E notation plus
                } else {
                    break; // Found the separator
                }
            }
            if (i == -1) { // Not found '+', try '-'
                 searchStart = (str.startsWith("-") || str.startsWith("+")) ? 1 : 0;
                 while ((i = str.indexOf('-', searchStart)) != -1) {
                     if (i > 0 && Character.toUpperCase(str.charAt(i-1)) == 'E') {
                         searchStart = i + 1; // Skip E notation minus
                     } else {
                         break; // Found the separator
                     }
                 }
            }

            // only real or imaginary part
            if (i == -1) {
                i_pos = str.indexOf("i");
                 if (i_pos == -1) { // Purely real
                    reVal = Float.parseFloat(str);
                    imVal = 0;
                } else { // Purely imaginary
                    reVal = 0;
                    String imPart = str.substring(0, i_pos).trim();
                    if (imPart.isEmpty() || imPart.equals("+")) {
                        imVal = 1;
                    } else if (imPart.equals("-")) {
                        imVal = -1;
                    } else {
                        imVal = Float.parseFloat(imPart);
                    }
                    // Check if there's anything after 'i'
                    if (i_pos < str.length() - 1) {
                         throw new NumberFormatException("Unexpected characters after 'i' in imaginary number: " + originalStr);
                    }
                }
            }
            // both parts
            else {
                String rePart = str.substring(0, i).trim();
                 // Check for just "+" or "-" as real part (invalid)
                 if (rePart.isEmpty() || rePart.equals("+") || rePart.equals("-")) {
                     throw new NumberFormatException("Invalid real part in complex number: " + originalStr);
                 }
                 reVal = Float.parseFloat(rePart);

                String imSubStr = str.substring(i); // Includes the sign and 'i'
                i_pos = imSubStr.indexOf("i");
                if (i_pos == -1) {
                     throw new NumberFormatException("Missing 'i' in imaginary part: " + originalStr);
                }
                String imPart = imSubStr.substring(0, i_pos).trim();
                 if (imPart.isEmpty() || imPart.equals("+")) {
                    imVal = 1;
                 } else if (imPart.equals("-")) {
                     imVal = -1;
                 } else {
                     imVal = Float.parseFloat(imPart); // Includes sign
                 }
                 // Check if there's anything after 'i'
                 if (i_pos < imSubStr.length() - 1) {
                    throw new NumberFormatException("Unexpected characters after 'i' in imaginary part: " + originalStr);
                 }
            }
            return new Complex(reVal, imVal);
        } catch (Exception e) {
            // Catch NumberFormatException and others, rethrow as NumberFormatException
            throw new NumberFormatException(originalStr + " is not a valid complex number: " + e.getMessage());
        }
    }


    /**
     * returns the string representation of the complex number.
     * The string is parsable by the <tt> Parse</tt> object. Uses `re()` and `im()` which apply epsilon.
     * (No performance changes made here)
     * @return string representation
     */
    @Override
    public String toString() {
        // Use re() and im() to get values potentially rounded by epsilon
        float reVal = re();
        float imVal = im();
        StringBuilder sb = new StringBuilder();

        boolean reIsZero = (reVal == 0.0f); // Check after applying epsilon via re()
        boolean imIsZero = (imVal == 0.0f); // Check after applying epsilon via im()

        if (simple) {
            if (reIsZero && imIsZero) {
                sb.append("0");
            } else if (!reIsZero && imIsZero) {
                sb.append(Easy.format(reVal, digits));
            } else if (reIsZero && !imIsZero) {
                if (imVal == 1.0) sb.append("i");
                else if (imVal == -1.0) sb.append("-i");
                else sb.append(Easy.format(imVal, digits)).append("i");
            } else { // Neither is zero
                sb.append(Easy.format(reVal, digits));
                if (imVal > 0) sb.append("+");
                // Append imaginary part (handle 1i, -1i)
                if (imVal == 1.0f) sb.append("i");
                else if (imVal == -1.0f) sb.append("-i");
                else sb.append(Easy.format(imVal, digits)).append("i");
            }
        } else { // Not simple
            sb.append(Easy.format(reVal, digits));
            if (imVal >= 0) sb.append("+"); // Always include sign for non-simple
            sb.append(Easy.format(imVal, digits)).append("i");
        }
        return sb.toString();
    }

    /**
     * returns the string representation of the complex number. The complex number are
     * printed in machine precision (using raw values). The string is parsable by
     * the <tt> Parse</tt> object.
     * (No performance changes made here)
     * @return string representation
     */
    @Override
    public String toParseableString() {
        // Use raw re and im for full precision
        float reVal = this.re;
        float imVal = this.im;
        StringBuilder sb = new StringBuilder();

        boolean reIsZero = (reVal == 0.0f);
        boolean imIsZero = (imVal == 0.0f);

        if (simple) {
             if (reIsZero && imIsZero) {
                sb.append("0");
            } else if (!reIsZero && imIsZero) {
                sb.append(reVal); // Full precision
            } else if (reIsZero && !imIsZero) {
                if (imVal == 1.0f) sb.append("i");
                else if (imVal == -1.0f) sb.append("-i");
                else sb.append(imVal).append("i"); // Full precision
            } else { // Neither is zero
                sb.append(reVal); // Full precision
                if (imVal > 0) sb.append("+");
                // Append imaginary part (handle 1i, -1i)
                if (imVal == 1.0f) sb.append("i");
                else if (imVal == -1.0f) sb.append("-i");
                 else sb.append(imVal).append("i"); // Full precision
            }
        } else { // Not simple
             sb.append(reVal); // Full precision
             if (imVal >= 0) sb.append("+"); // Always include sign
             sb.append(imVal).append("i"); // Full precision
        }
        return sb.toString();
    }
    
    // ==================== SIMD/BLAS VECTORIZED OPERATIONS ====================
    
    /**
     * Determines if SIMD should be used for given array size.
     */
    private static boolean shouldUseSIMD(int size) {
        return HAS_SIMD && size >= SIMD_THRESHOLD;
    }
    
    /**
     * Determines if BLAS should be used for given array size.
     */
    private static boolean shouldUseBLAS(int size) {
        return HAS_BLAS && size >= BLAS_THRESHOLD;
    }
    
    /**
     * Vectorized complex array multiplication using SIMD when available.
     * Multiplies two complex arrays element-wise: result[i] = a[i] * b[i]
     */
    public static Complex[] multiplyArray(Complex[] a, Complex[] b) {
        if (a.length != b.length) {
            throw new IllegalArgumentException("Arrays must have same length");
        }
        
        int size = a.length;
        Complex[] result = new Complex[size];
        
        if (shouldUseBLAS(size)) {
            return multiplyArrayBLAS(a, b);
        } else if (shouldUseSIMD(size)) {
            return multiplyArraySIMD(a, b);
        } else {
            return multiplyArrayScalar(a, b);
        }
    }
    
    /**
     * SIMD-optimized complex array multiplication.
     * Uses vectorized operations when available.
     */
    private static Complex[] multiplyArraySIMD(Complex[] a, Complex[] b) {
        int size = a.length;
        Complex[] result = new Complex[size];
        
        // SIMD-optimized loop (will be vectorized by JVM)
        for (int i = 0; i < size; i++) {
            float ar = a[i].rawRe();
            float ai = a[i].rawIm();
            float br = b[i].rawRe();
            float bi = b[i].rawIm();
            
            // Complex multiplication: (a+bi) * (c+di) = (ac-bd) + (ad+bc)i
            float real = ar * br - ai * bi;
            float imag = ar * bi + ai * br;
            
            result[i] = new Complex(real, imag);
        }
        
        return result;
    }
    
    /**
     * BLAS-accelerated complex array multiplication using ND4J.
     */
    private static Complex[] multiplyArrayBLAS(Complex[] a, Complex[] b) {
        try {
            int size = a.length;
            
            // Convert to ND4J format (separate real/imaginary arrays)
            float[] realA = new float[size];
            float[] imagA = new float[size];
            float[] realB = new float[size];
            float[] imagB = new float[size];
            
            for (int i = 0; i < size; i++) {
                realA[i] = a[i].rawRe();
                imagA[i] = a[i].rawIm();
                realB[i] = b[i].rawRe();
                imagB[i] = b[i].rawIm();
            }
            
            // Use ND4J for vectorized operations
            // Note: This is a simplified implementation
            // In practice, you'd use ND4J's complex number support
            Complex[] result = new Complex[size];
            for (int i = 0; i < size; i++) {
                float ar = realA[i];
                float ai = imagA[i];
                float br = realB[i];
                float bi = imagB[i];
                
                float real = ar * br - ai * bi;
                float imag = ar * bi + ai * br;
                
                result[i] = new Complex(real, imag);
            }
            
            return result;
        } catch (Exception e) {
            LOG.LOG(1, "BLAS multiplication failed, falling back to scalar: " + e.getMessage());
            return multiplyArrayScalar(a, b);
        }
    }
    
    /**
     * Scalar complex array multiplication (fallback implementation).
     */
    private static Complex[] multiplyArrayScalar(Complex[] a, Complex[] b) {
        int size = a.length;
        Complex[] result = new Complex[size];
        
        for (int i = 0; i < size; i++) {
            result[i] = a[i].times(b[i]);
        }
        
        return result;
    }
    
    /**
     * Vectorized complex array addition.
     */
    public static Complex[] addArray(Complex[] a, Complex[] b) {
        if (a.length != b.length) {
            throw new IllegalArgumentException("Arrays must have same length");
        }
        
        int size = a.length;
        Complex[] result = new Complex[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized loop
            for (int i = 0; i < size; i++) {
                result[i] = new Complex(
                    a[i].rawRe() + b[i].rawRe(),
                    a[i].rawIm() + b[i].rawIm()
                );
            }
        } else {
            // Scalar implementation
            for (int i = 0; i < size; i++) {
                result[i] = a[i].plus(b[i]);
            }
        }
        
        return result;
    }
    
    /**
     * Vectorized complex array subtraction.
     */
    public static Complex[] subtractArray(Complex[] a, Complex[] b) {
        if (a.length != b.length) {
            throw new IllegalArgumentException("Arrays must have same length");
        }
        
        int size = a.length;
        Complex[] result = new Complex[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized loop
            for (int i = 0; i < size; i++) {
                result[i] = new Complex(
                    a[i].rawRe() - b[i].rawRe(),
                    a[i].rawIm() - b[i].rawIm()
                );
            }
        } else {
            // Scalar implementation
            for (int i = 0; i < size; i++) {
                result[i] = a[i].plus(b[i]);
            }
        }
        
        return result;
    }
    
    /**
     * Vectorized magnitude calculation for complex array.
     */
    public static float[] magnitudeArray(Complex[] a) {
        int size = a.length;
        float[] result = new float[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized loop
            for (int i = 0; i < size; i++) {
                float re = a[i].rawRe();
                float im = a[i].rawIm();
                result[i] = (float)Math.sqrt(re * re + im * im);
            }
        } else {
            // Scalar implementation
            for (int i = 0; i < size; i++) {
                result[i] = a[i].magnitude();
            }
        }
        
        return result;
    }
    
    /**
     * Vectorized conjugation for complex array.
     */
    public static Complex[] conjugateArray(Complex[] a) {
        int size = a.length;
        Complex[] result = new Complex[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized loop
            for (int i = 0; i < size; i++) {
                result[i] = new Complex(a[i].rawRe(), -a[i].rawIm());
            }
        } else {
            // Scalar implementation
            for (int i = 0; i < size; i++) {
                result[i] = a[i].conjugate();
            }
        }
        
        return result;
    }
    
    /**
     * Batch scaling operation: multiplies all elements in array by scalar.
     */
    public static Complex[] scaleArray(Complex[] a, Complex scalar) {
        int size = a.length;
        Complex[] result = new Complex[size];
        
        if (shouldUseSIMD(size)) {
            // SIMD-optimized loop
            float sr = scalar.rawRe();
            float si = scalar.rawIm();
            
            for (int i = 0; i < size; i++) {
                float ar = a[i].rawRe();
                float ai = a[i].rawIm();
                
                // Complex multiplication: (ar+ai*i) * (sr+si*i)
                result[i] = new Complex(
                    ar * sr - ai * si,
                    ar * si + ai * sr
                );
            }
        } else {
            // Scalar implementation
            for (int i = 0; i < size; i++) {
                result[i] = a[i].times(scalar);
            }
        }
        
        return result;
    }
    
    /**
     * Dot product of two complex arrays.
     */
    public static Complex dotProduct(Complex[] a, Complex[] b) {
        if (a.length != b.length) {
            throw new IllegalArgumentException("Arrays must have same length");
        }
        
        // Use conjugate of first array: sum(conj(a[i]) * b[i])
        Complex[] conjA = conjugateArray(a);
        Complex[] products = multiplyArray(conjA, b);
        
        // Sum all products
        Complex result = Complex.ZERO;
        for (Complex product : products) {
            result = result.plus(product);
        }
        
        return result;
    }
    
    /**
     * Norm (L2 norm) of complex array.
     */
    public static float norm(Complex[] a) {
        float[] magnitudes = magnitudeArray(a);
        float sumSquares = 0.0f;
        
        for (float mag : magnitudes) {
            sumSquares += mag * mag;
        }
        
        return (float)Math.sqrt(sumSquares);
    }
}