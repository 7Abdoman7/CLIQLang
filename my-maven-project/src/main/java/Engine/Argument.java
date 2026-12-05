

package Engine;

/**
 * abstract template class for objects which can be treated as
 * arguments for mathematical operations, i.e. complex numbers,
 * vectors, matrices.
 * @see Complex
 * @see Vect
 * @see Braket
 * @see Matrix
 */
public abstract class Argument extends MathObject {
    public Argument() { }
    public Argument(MathObject o) {}

    /**
     * equality predicate
     */
    public abstract boolean equals(MathObject m1); 

}
