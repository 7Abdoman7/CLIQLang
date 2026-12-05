

package Engine;

/**
 * Interface to be implemented by classes that want to be notified about computation
 * events of gates. This is necessary when a longer computation is done with the
 * implictApply methods of BinaryOp. Since there no new variables are generated, no
 * mathlib events are fired.
 * @see BinaryOp
 * @see Gate
 */
public interface ComputationEventListener {
    /** called when a computationEvent occured */
    public void computationEvent(ComputationEvent e);
}
