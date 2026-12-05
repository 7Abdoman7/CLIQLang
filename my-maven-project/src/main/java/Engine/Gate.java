package Engine;

/**
 * Type alias for backward compatibility - delegates to QuantumGate
 */
public class Gate extends QuantumGate {
    public Gate(int n) {
        super(n);
    }
    
    public Gate(MathObject o) {
        super(o);
    }
    
    public Gate(String gate_descr, String matrixName) {
        super(gate_descr, matrixName);
    }
    
    public Gate(int n, int matrixPos, String matrixName) {
        super(n, matrixPos, matrixName);
    }
}
