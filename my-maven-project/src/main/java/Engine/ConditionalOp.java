

package Engine;

/**
 * Class representing conditional operators like "==", "!=","&&", "||"
 */
public class ConditionalOp extends Operator {
    private String data;

    /**
     * creates a conditional operator specified by data. Allowed 
     * parameters are "==", "!=", "&&", "||", "<", ">", "<=", ">=", "+", "-", "*", "/"
     */
    public ConditionalOp(String data) {
	this.data = data;
    }

    /**
     * applies the contitional operator between the two arguments given by a1, a2
     * @param a1 left hand side argument
     * @param a2 right hand side argument
     * @return boolean as complex number (re() = 0 for false)
     */
    public MathObject apply(Argument a1, Argument a2) {
	if (data.equals("==")) return new Complex((a1.equals(a2) ? 1 : 0));
	else if (data.equals("!=")) return new Complex((a1.equals(a2) ? 0: 1));
	else if (data.equals("||")) {
	    if (a1 instanceof Complex && a2 instanceof Complex) 
		return new Complex( ((((Complex)a1).re() != 0 || ((Complex)a1).im() != 0 || ((Complex)a2).re() != 0 || ((Complex)a2).im() != 0) ? 1 : 0));
	}
	else if (data.equals("&&")) {
	    if (a1 instanceof Complex && a2 instanceof Complex) 
		return new Complex( ((
(((Complex)a1).re() != 0 || ((Complex)a1).im() != 0) && (((Complex)a2).re() != 0 || ((Complex)a2).im() != 0)) ? 1 : 0));
	}
	else if (data.equals("<")) {
	    return applyComparisonOperator(a1, a2, (x, y) -> x < y ? 1.0 : 0.0);
	}
	else if (data.equals(">")) {
	    return applyComparisonOperator(a1, a2, (x, y) -> x > y ? 1.0 : 0.0);
	}
	else if (data.equals("<=")) {
	    return applyComparisonOperator(a1, a2, (x, y) -> x <= y ? 1.0 : 0.0);
	}
	else if (data.equals(">=")) {
	    return applyComparisonOperator(a1, a2, (x, y) -> x >= y ? 1.0 : 0.0);
	}
	else if (data.equals("+")) {
	    return applyArithmeticOperator(a1, a2, (x, y) -> x + y);
	}
	else if (data.equals("-")) {
	    return applyArithmeticOperator(a1, a2, (x, y) -> x - y);
	}
	else if (data.equals("*")) {
	    return applyArithmeticOperator(a1, a2, (x, y) -> x * y);
	}
	else if (data.equals("/")) {
	    return applyArithmeticOperator(a1, a2, (x, y) -> y != 0 ? x / y : Double.NaN);
	}
	throw new UnsupportedOperationException("Unsupported conditional operator: " + data);
    }

    /**
     * Helper method for comparison operators
     */
    private MathObject applyComparisonOperator(Argument a1, Argument a2, java.util.function.BinaryOperator<Double> comparator) {
        if (a1 instanceof Complex && a2 instanceof Complex) {
            Complex c1 = (Complex) a1;
            Complex c2 = (Complex) a2;
            boolean result = comparator.apply((double)c1.re(), (double)c2.re()) > 0;
            return new Complex(result ? 1 : 0);
        }
        return new Complex(0);
    }

    /**
     * Helper method for arithmetic operators
     */
    private MathObject applyArithmeticOperator(Argument a1, Argument a2, java.util.function.DoubleBinaryOperator operation) {
        if (a1 instanceof Complex && a2 instanceof Complex) {
            Complex c1 = (Complex) a1;
            Complex c2 = (Complex) a2;
            float realResult = (float)operation.applyAsDouble(c1.re(), c2.re());
            float imagResult = (float)operation.applyAsDouble(c1.im(), c2.im());
            return new Complex(realResult, imagResult);
        }
        return new Complex(0);
    }

    /**
     * string representation of the conditional operator
     */
    public String toString() {
	return data;
    }

}
