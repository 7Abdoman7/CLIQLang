

package Engine;

/**
 * Class representing an unary operator. Implemented are +,-,'(transpose), " (complex
 * conjugate), s(sin), c(cos), e(exp), l(log), q(sqrt).
 * @see Tokenizer
 * @see BinaryOp
 * @see Parse
 */
public class UnaryOp extends Operator {
    private char data;

    /**
     * creates a unary operator of the given type
     */
    public UnaryOp(char c) {
	data = c;
    }

    /**
     * dispatch method. Since at compile time the bindings are not known, the Parse class
     * needs to have this generic method.
     * @see BinaryOp#apply(MathObject, MathObject)
     */
    public MathObject apply(MathObject o1) {
	MathObject result = null;
	if (o1 instanceof Vect) result = apply((Vect) o1);
	else if (o1 instanceof Matrix) result = apply((Matrix) o1);
	else if (o1 instanceof Complex) result = apply((Complex) o1);
	else if (o1 instanceof Gate) result = apply((Gate) o1);
	return result;
    }

    /**
     * applies the unary operator to a complex number
     */
    public MathObject apply(Complex c1) {
	switch (data) {
	case '-' : { return c1.negative();}
	case '+' : { return c1; }
	case '\'': { return c1; }
	case '"' : { return c1.conjugate();}
	case 's': { return applySin(c1); }
	case 'c': { return applyCos(c1); }
	case 'e': { return applyExp(c1); }
	case 'l': { return applyLog(c1); }
	case 'q': { return applySqrt(c1); }
	}
	throw new UnsupportedOperationException("Unsupported unary operator: " + data);
    }

    /**
     * applies sine to complex number
     */
    private Complex applySin(Complex c) {
        float real = c.re();
        float imag = c.im();
        return new Complex((float)Math.sin(real) * (float)Math.cosh(imag), (float)Math.cos(real) * (float)Math.sinh(imag));
    }

    /**
     * applies cosine to complex number
     */
    private Complex applyCos(Complex c) {
        float real = c.re();
        float imag = c.im();
        return new Complex((float)Math.cos(real) * (float)Math.cosh(imag), -(float)Math.sin(real) * (float)Math.sinh(imag));
    }

    /**
     * applies exponential to complex number
     */
    private Complex applyExp(Complex c) {
        float magnitude = (float)Math.exp(c.re());
        return new Complex(magnitude * (float)Math.cos(c.im()), magnitude * (float)Math.sin(c.im()));
    }

    /**
     * applies natural logarithm to complex number
     */
    private Complex applyLog(Complex c) {
        float magnitude = c.magnitude();
        float angle = (float)Math.atan2(c.im(), c.re());
        return new Complex((float)Math.log(magnitude), angle);
    }

    /**
     * applies square root to complex number
     */
    private Complex applySqrt(Complex c) {
        float magnitude = c.magnitude();
        float angle = (float)Math.atan2(c.im(), c.re());
        float sqrtMagnitude = (float)Math.sqrt(magnitude);
        return new Complex(sqrtMagnitude * (float)Math.cos(angle/2), sqrtMagnitude * (float)Math.sin(angle/2));
    }

    /**
     * applies the unary operator to a vect object
     */
    public MathObject apply(Vect v1) {
	Vect result;
	if (v1 instanceof Braket) result = new Braket((Braket)v1);
	else result = new Vect(v1);

	switch (data) {
	case '-' : { result.negative(); break; }
	case '\'': { result.transpose(); break; }
	case '"' : { result.conjugate(); break; }
	}
	return result;
    }

    /**
     * applies the unary operator to a matrix object
     */
    public MathObject apply(Matrix m1) {
	Matrix result = new Matrix(m1);
	switch (data) {
	case '-' : { result.negative(); break; }
	case '\'': { result.transpose(); break; }
	case '"' : { result.conjugate(); break;   }
	}
	return result;
    }

    /**
     * applies the unary operator to a gate object
     */
    public MathObject apply(Gate g1) {
	Gate result = new Gate(g1);
	switch (data) {
	case '-' : { result.negative(); break; }
	case '\'': { result.transpose(); break; }
	case '"' : { result.conjugate(); break;   }
	}
	return result;
    }

    /**
     * returns whether the unary operator this object represents is a leading
     * unary operator, i.e. +,-
     */
    public boolean leadingUnaryOp() {
	if ((data == '+') || (data == '-')) return true;
	else return false;
    }

    /**
     * returns string representation of the operator
     */
    public String toString() {
	return new Character(data).toString();
    }
}
