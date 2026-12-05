

package Engine;

/**
 * Class representing an assignment operation. Identified by the <tt>Tokenizer</tt>
 * class and executed by the <tt>Parse</tt> class.
 * @see Tokenizer
 * @see Parse
 */
public class Assignment extends MathObject{

    /**
     * creates an assignment object
     */
    public Assignment() {
    }

    /**
     * returns the string representation of the assignment ("=").
     */
    public String toString() {
	return "=";
    }

}
