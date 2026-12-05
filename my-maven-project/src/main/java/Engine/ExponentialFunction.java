

package Engine;

/**
 * Class representing the complex exp() function. It can operate on complex numbers and
 * on quadratic matrices.
 * @see MathMap
 * @see Parse
 */
public class ExponentialFunction extends MathMap {
    private String data;

    /**
     * creates the exp function
     */
    public ExponentialFunction() {
	data = new String("exp");
    }

    /**
     * applies the exp function to either a complex number or a quadratic matrix. The
     * exp for quadratic matrices is calculated in a power series which terminates if
     * the norm of the k-th term is smaller eps.
     * @see Complex
     * @see Norm
     */
    public MathObject apply(MathObject o) {
	if (o instanceof Complex) {
	    return new Complex((float)Math.cos(((Complex)o).im()),(float)Math.sin(((Complex)o).im())).times((float)Math.exp(((Complex)o).re()));
	}
	else if (o instanceof Matrix){
	    if (((Matrix)o).n() == ((Matrix)o).m()) {
		// one matrix
		Matrix expTerm = new Matrix(((Matrix)o).n());

		Matrix result = new Matrix(((Matrix)o).n(), ((Matrix)o).m());
		Norm norm = new Norm();
		QuantumOperations op = new QuantumOperations('*');
		QuantumOperations div = new QuantumOperations('/');
		QuantumOperations plus = new QuantumOperations('+');
		Complex fac = new Complex(1);
		long n = 0; 
		String cont = null;

		while (Math.abs(((Complex)norm.apply(expTerm)).magnitude()) > Complex.eps && n < 1000){
		    result = (Matrix) plus.apply(result, expTerm);
		    n++;
		    expTerm = (Matrix)div.apply(expTerm, new Complex(n));
		    expTerm = (Matrix)op.apply(expTerm, o);
		}
		if (n < 1000) return result;
		else {
		    LOG.LOG(0, "argument did not converge");
		    throw new ArithmeticException("Matrix exponential did not converge within 1000 iterations");
		}
	    }
	}
	LOG.LOG(0, "exp not defined for argument");
	throw new IllegalArgumentException("exp() not defined for argument of type: " + o.getClass().getSimpleName());
    }

    /**
     * returns string representation of the exp map
     */
    public String toString() {
	return data;
    }

}
