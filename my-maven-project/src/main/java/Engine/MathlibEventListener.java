

package Engine;

/**
 * this interface is implemented by classes who would like to be notified about
 * variable changes in the Mathlib class.
 * @see Mathlib
 * @see MathlibEvent
 * @see ComputationEventListener
 */
public interface MathlibEventListener {

    /**
     * method called when a variable is added
     */
    public void addVariable(MathlibEvent e);
    /**
     * method called when a variable is removed
     */
    public void removeVariable(MathlibEvent e);
    /**
     * method called when a variable changes it's value,name or category
     */
    public void changeVariable(MathlibEvent e);

}
