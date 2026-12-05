

package Engine;

/**
 * generic class for a mathematical one-argument function. It is not directly 
 * instantiated.
 * @see ExpMap
 * @see Command
 */
public class MathMap extends MathObject {

    /**
     * generic constructor
     */ 
    public MathMap() {
    }

    /**
     * generic apply routine common for all MathMaps
     */
    public MathObject apply(MathObject o) {
	return o;
    }

}

