package Engine;

import CLIQ.CLI.Circuit;
import CLIQ.CLI.GateOperation;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.BeforeEach;
import static org.junit.jupiter.api.Assertions.*;

import java.util.ArrayList;
import java.util.HashMap;

/**
 * Test class for CLIQ optimization functionality
 */
public class OptimizationTest {
    
    private Circuit noiselessCircuit;
    private Circuit noisyCircuit;
    
    @BeforeEach
    void setUp() {
        // Create a simple noiseless circuit
        ArrayList<GateOperation> noiselessOps = new ArrayList<>();
        HashMap<String, Engine.Matrix> customMatrices = new HashMap<>();
        noiselessCircuit = new Circuit(noiselessOps, customMatrices, 2);
        
        // Create a circuit with noise
        ArrayList<GateOperation> noisyOps = new ArrayList<>();
        noisyCircuit = new Circuit(noisyOps, customMatrices, 2, 
            0.1, 1.0, 0.0, 0.0, 0.0, 0.0); // 10% depolarizing noise
    }
    
    @Test
    void testNoiselessCircuitDetection() {
        assertTrue(noiselessCircuit.isStrictlyNoiseless(), 
            "Circuit without noise parameters should be detected as noiseless");
    }
    
    @Test
    void testNoisyCircuitDetection() {
        assertFalse(noisyCircuit.isStrictlyNoiseless(), 
            "Circuit with noise parameters should not be detected as noiseless");
    }
    
    @Test
    void testStateVectorPool() {
        StateVectorPool pool = new StateVectorPool(10);
        
        // Test pool initialization
        assertNotNull(pool, "Pool should be initialized");
        
        // Test acquiring and releasing state vectors
        Braket stateVector = pool.acquire(2);
        assertNotNull(stateVector, "Should acquire a valid state vector");
        
        pool.release(stateVector);
        
        // Pool should still be functional after release
        Braket anotherVector = pool.acquire(2);
        assertNotNull(anotherVector, "Should still be able to acquire state vectors");
    }
    
    
    
    @Test
    void testOptimizedShotExecutorCreation() {
        // Test that OptimizedShotExecutor can be created without errors
        assertDoesNotThrow(() -> {
            OptimizedShotExecutor executor = new OptimizedShotExecutor();
            assertNotNull(executor, "Executor should be created successfully");
        }, "OptimizedShotExecutor creation should not throw exceptions");
    }
}