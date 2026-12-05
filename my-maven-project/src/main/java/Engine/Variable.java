

package Engine;

/**
 * Class representing a variable. This class is used by the <tt>Tokenizer</tt> and
 * <tt>Parse</tt> class to identify variables which get a value assigned during
 * a parse process.
 * @see Parse
 * @see Tokenizer
 */
public class Variable extends MathObject {
    private String name;

    /**
     * creates a variable object with the given name
     */
    public Variable(String name) {
	this.name = name;
    }

    /**
     * returns the name of the variable
     */
    public String toString() {
	return name;
    }
}
