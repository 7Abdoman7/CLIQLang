package Engine;

import CLIQ.CLI.*;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.*;

import java.util.*;

/**
 * Simple test for shot optimization that compiles correctly
 */
public class SimpleShotOptimizationTest {
    
    @Test
    void testCircuitNoiseDetection() {
        // Test noise detection functionality
        List<GateOperation> operations = new ArrayList<>();
        Map<String, Matrix> customMatrices = new HashMap<>();
        
        // Test noiseless circuit
        Circuit noiseless = new Circuit(operations, customMatrices, 5);
        assertTrue(noiseless.isStrictlyNoiseless());
        assertFalse(noiseless.hasNoiseConfiguration());
        
        // Test noisy circuit
        Circuit noisy = new Circuit(operations, customMatrices, 5, 
                                  0.01, 0.99, 0.005, 0.002, 0.002, 0.001);
        assertFalse(noisy.isStrictlyNoiseless());
        assertTrue(noisy.hasNoiseConfiguration());
    }
    
    @Test
    void testOptimizedShotExecutorCreation() {
        // Test that we can create the optimized executor
        OptimizedShotExecutor.Config config = new OptimizedShotExecutor.Config();
        config.enableParallel = true;
        
        assertDoesNotThrow(() -> {
            OptimizedShotExecutor executor = new OptimizedShotExecutor(config);
            assertNotNull(executor);
        });
    }
    
    @Test
    void testStateVectorPool() {
        // Test state vector pooling
        StateVectorPool pool = new StateVectorPool(5);
        
        // Acquire a state
        Braket state = pool.acquire(5);
        assertNotNull(state);
        assertEquals(5, state.n);
        
        // Release state
        pool.release(state);
        
        // Check statistics
        StateVectorPool.PoolStatistics stats = pool.getStatistics();
        assertNotNull(stats);
        assertTrue(stats.getMaxSize() >= 0);
    }
    
    @Test
    void testProbabilityCalculation() {
        // Test enhanced probability calculation
        Braket state = new Braket(2); // 2 qubits
        
        // Set to |00⟩ state
        state.resetToZero();
        
        // Calculate probabilities
        double[] probabilities = QuantumMeasurement.getOptimizedProbDistribution(state);
        assertNotNull(probabilities);
        assertEquals(4, probabilities.length); // 2^2 = 4 basis states
        
        // For |00⟩ state, probability should be 1.0 for |00⟩ and 0 for others
        assertEquals(1.0, probabilities[0], 0.001); // |00⟩
        assertEquals(0.0, probabilities[1], 0.001); // |01⟩
        assertEquals(0.0, probabilities[2], 0.001); // |10⟩
        assertEquals(0.0, probabilities[3], 0.001); // |11⟩
    }
    
    @Test
    void testPerformanceMetrics() {
        // Test performance metrics
        OptimizedShotExecutor.Config config = new OptimizedShotExecutor.Config();
        config.enableMetrics = true;
        OptimizedShotExecutor executor = new OptimizedShotExecutor(config);
        
        // Get initial metrics
        OptimizedShotExecutor.PerformanceMetrics metrics = executor.getPerformanceMetrics();
        assertNotNull(metrics);
        assertEquals(0, metrics.getTotalShotsExecuted());
        
        // Reset metrics
        executor.resetMetrics();
        
        // Verify reset
        OptimizedShotExecutor.PerformanceMetrics resetMetrics = executor.getPerformanceMetrics();
        assertEquals(0, resetMetrics.getTotalShotsExecuted());
    }
    
    @Test
    void testOptimizationConfiguration() {
        // Test different optimization configurations
        OptimizedShotExecutor.Config config = new OptimizedShotExecutor.Config();
        
        // Test default values
        assertTrue(config.enableParallel);
        assertTrue(config.threadPoolSize > 0);
        assertTrue(config.statePoolSize > 0);
        
        // Test modification
        config.enableParallel = false;
        config.threadPoolSize = 1;
        config.statePoolSize = 5;
        
        assertFalse(config.enableParallel);
        assertEquals(1, config.threadPoolSize);
        assertEquals(5, config.statePoolSize);
    }
}
