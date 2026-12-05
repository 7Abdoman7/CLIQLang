

package Engine;

/**
 * Class representing a computation event. This event type is generated when
 * the implicitApply method of the BinaryOp class is executed.
 * @see ComputationEventListener
 * @see Mathlib
 */
public class ComputationEvent {
    /** computation started */
    public static int STARTED = 1;
    /** computation in progress */
    public static int IN_PROGRESS = 2;
    /** computation done */
    public static int DONE = 3;

    private MathObject variable;
    private MathObject operator;
    private int action;
    private int currentStep;
    private int maxStep;

    /**
     * creates a ComputationEvent
     * @param operator originating operator
     * @param variable affected variable
     * @param currentStep current step in computation
     * @param maxStep maximum steps in computation
     * @param action action code
     */
    public ComputationEvent(MathObject operator, MathObject variable, int currentStep, int maxStep, int action) {
	this.operator = operator;
	this.variable = variable;
	this.action = action;
	this.currentStep = currentStep;
	this.maxStep = maxStep;
    }

    /**
     * returns action code
     */
    public int getAction() {
	return action;
    }

    /**
     * returns affected variable
     */
    public MathObject getVariable() { 
	return variable;
    }

    /**
     * returns originating operator
     */
    public MathObject getOperator() {
	return operator;
    }

    /**
     * returns max steps in computation
     */
    public int getMaxStep() {
	return maxStep;
    }

    /**
     * returns current step in computation
     */
    public int getCurrentStep() {
	return currentStep;
    }
}
