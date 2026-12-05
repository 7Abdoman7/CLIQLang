

package Engine;

/**
 * Class representing a string in the MathObject structure. It can be parsed
 * with the syntax "abc".
 * @see Tokenizer
 * @see Parse
 */
public class StringArgument extends Argument {
    /** holds teh string */
    protected String string;

    /**
     * creates a string argument from a given string
     */
    public StringArgument(String string) {
	this.string = string;
    }

    /**
     * clone constructor
     */
    public StringArgument(MathObject o) {
	if (o instanceof StringArgument) {
	    this.string = ((StringArgument)o).toString();
	}
    }

    /**
     * clone method
     */
    public Object clone() {
	return new StringArgument(this);
    }


    /**
     * returns the StringArgument as a string, i.e. abc
     */
    public String toString() {
	return string;
    }

    /**
     * returns the StringArgument as a parsable string, i.e. "abc"
     */
    public String toParseableString() {
	return "\""+ toString() + "\"";
    }

    /**
     * equality predicate
     */
    public boolean equals(MathObject o1) {
	try {
	    return (string.equals(((StringArgument)o1).string) ? true: false);
	} catch (Exception e) { return false; }
    }
}
