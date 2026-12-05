

package Engine;

/**
 * Class representing a norm map. For vectors it is the L_2 norm, for matrices it is
 * the maximums norm.
 * @see ExpMap
 */
public class Norm extends MathMap {
    private String data = "";

    /**
     * creates a norm map
     */
    public Norm() {
	data = new String("norm");
    }

    /**
     * calculates the norm of a MathObeject. Valid arguments are: complex numbers, vectors, brakets,
     * matrices.
     * @return real number in complex form
     */
    public MathObject apply(MathObject o) {
	Complex norm;
	BinaryOp op = new BinaryOp('*');

	if (o instanceof Complex) {
	    Complex c = (Complex) o;
	    return new Complex(c.magnitude());
	}
	else if (o instanceof Vect) {
	    Vect o_dagger = new Vect((Vect)o);
	    o_dagger.transpose(); o_dagger.conjugate();
	    norm= new Complex((float)Math.sqrt((((Complex)op.apply(o, o_dagger)).magnitude())));
	    return norm;
	}
	else if (o instanceof Braket) {
	    Braket o_dagger = new Braket((Braket)o);
	    o_dagger.transpose(); o_dagger.conjugate();
	    norm= new Complex((float)Math.sqrt((((Complex)op.apply(o, o_dagger)).magnitude())));
	    return norm;
	}
	else if (o instanceof Matrix) {
	    double max = 0, val = 0;
	    for (int i = 0; i < ((Matrix)o).n(); i++) {
		for (int j = 0; j < ((Matrix)o).m(); j++) {
		    val = Math.abs(((Matrix)o).getElement(i,j).magnitude());
		    if (val > max) max = val;
		}
	    }
	    return new Complex((float)max);
	}

	LOG.LOG(0, "norm() not defined for specified argument");
	throw new IllegalArgumentException("norm() not defined for argument of type: " + o.getClass().getSimpleName());
    }

    /**
     * returns string representation
     */
    public String toString() {
	return data;
    }

}
