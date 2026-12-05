

package Engine;
//------------------------------------------------------------------------------
//------------------------------------------------------------------------------
// MathObjects

/**
 * Generic class for mathematical entities in the mathlib package.
 * Arguments like complex numbers as well as operators are derived from this 
 * object. It is intensely used by the <tt>Parse</tt> and the <tt>Tokenizer</tt>
 * objects.
 * @see Parse
 * @see Tokenizer
 * @see Complex
 */
public class MathObject implements Cloneable {

    /**
     * holds a reference to an instantiated <tt>Mathlib</tt> object.
     */
    public static Mathlib mathlib = null;

    /**
     * generic constructor
     */
    public MathObject() {
    }

    /**
     * clone instructor
     */
    public MathObject(MathObject o) {
    }

    /**
     * clone method
     */
    public Object clone() {
	return new MathObject(this);
    }

    /**
     * returns a string representation of the object (not necessarily parseable).
     * @see MathObject#toParseableString
     */
    public String toString() {
	return new String("");
    }

    /**
     * returns a parseable representation of the object
     * @see MathObject#toString
     */
    public String toParseableString() {
	return toString();
    }
}

