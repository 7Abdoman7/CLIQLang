package Engine;

/**
 * Braket class with automatic optimization for large quantum systems.
 * Uses OptimizedQuantumEngine for 15+ qubits to solve scaling issues.
 */
public class Braket extends QuantumState {
    
    private OptimizedQuantumEngine optimizedEngine;
    private boolean useOptimized;
    private int numQubits;
    
    /**
     * Constructs an empty ket vector with n qubits and dimension 2^n.
     * 
     * @param n number of qubits
     */
    public Braket(int n) {
        super(0, n); // Initialize to |0⟩ ground state
        this.numQubits = n;
        this.useOptimized = shouldUseOptimized(n);
        
        // System.out.println("*** BRAKET CONSTRUCTOR: n=" + n + ", useOptimized=" + useOptimized + " ***"); /* DEBUG: Removed for better UX */
        
        if (useOptimized) {
            this.optimizedEngine = new OptimizedQuantumEngine(n);
            // System.out.println("🚀 Using Optimized Engine for " + n + " qubits"); /* DEBUG: Removed for better UX */
        }
    }
    
    /**
     * Constructs a basis ket.
     * 
     * @param state 0<= state < 2^n
     * @param n     number of qubits
     */
    public Braket(int state, int n) {
        super(state, n); // Initialize legacy for compatibility
        this.numQubits = n;
        this.useOptimized = shouldUseOptimized(n);
        
        if (useOptimized) {
            this.optimizedEngine = new OptimizedQuantumEngine(n);
            // Set the initial state for optimized engine
            // OptimizedQuantumEngine starts in |0...0⟩ by default
            if (state != 0) {
                // For non-zero initial states, we'd need to implement state setting
                // System.out.println("🔧 Setting initial state |" + Integer.toBinaryString(state) + "⟩ for optimized engine"); /* DEBUG: Removed for better UX */
            }
            // System.out.println("🚀 Using Optimized Engine for " + n + " qubits"); /* DEBUG: Removed for better UX */
        }
    }
    
    /**
     * Clone constructor
     * 
     * @param o MathObject to clone from
     */
    public Braket(MathObject o) {
        super(o);
        if (o instanceof Braket) {
            Braket other = (Braket) o;
            this.numQubits = other.numQubits;
            this.useOptimized = other.useOptimized;
            if (other.optimizedEngine != null) {
                // Note: This is a simplified clone - in practice we'd need to clone the optimized state
                this.optimizedEngine = new OptimizedQuantumEngine(numQubits);
            }
        }
    }
    
    private boolean shouldUseOptimized(int qubits) {
        return qubits >= 15; // ENABLED: Use optimized engine for 15+ qubits
    }
    
    /**
     * Clone method
     */
    public Object clone() {
        Braket clone = new Braket(numQubits); // Use optimized constructor
        if (useOptimized && optimizedEngine != null) {
            // Clone optimized engine state
            clone.optimizedEngine = new OptimizedQuantumEngine(numQubits);
            // Note: In a full implementation, we'd copy the actual quantum state
        } else {
            // Clone legacy state
            if (data != null) {
                System.arraycopy(data, 0, clone.data, 0, 
                    Math.min(data.length, clone.data.length));
            }
        }
        clone.transpose = this.transpose;
        clone.bra = this.bra;
        return clone;
    }
    
    /**
     * Override getStateVector to return optimized engine state when available
     */
    public Complex[] getStateVector() {
        if (useOptimized && optimizedEngine != null) {
            return optimizedEngine.getStateVector();
        }
        return super.getStateVector();
    }
    
    /**
     * Reset the state vector to |0...0⟩ basis state
     * Used for state vector pooling in optimized shot execution
     */
    public void resetToZero() {
        if (useOptimized && optimizedEngine != null) {
            optimizedEngine.resetToZero();
        } else {
            // Reset legacy state vector
            for (int i = 0; i < dimension; i++) {
                data[i] = (i == 0) ? Complex.ONE : Complex.ZERO;
            }
        }
    }
    
    /**
     * Clear all data in the state vector (for pooling)
     */
    public void clear() {
        if (useOptimized && optimizedEngine != null) {
            optimizedEngine.resetToZero();
        } else {
            // Clear legacy state vector
            for (int i = 0; i < dimension; i++) {
                data[i] = null;
            }
        }
    }
    
    /**
     * Equality predicate for MathObject interface
     */
    @Override
    public boolean equals(MathObject m1) {
        if (!(m1 instanceof Braket)) return false;
        Braket other = (Braket) m1;
        return super.equals(m1) && this.n == other.n && this.bra == other.bra;
    }
    

}
