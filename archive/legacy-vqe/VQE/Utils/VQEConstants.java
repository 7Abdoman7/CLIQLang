package CLIQ.VQE.Utils;

/**
 * Constants used throughout the VQE implementation.
 * Contains default values, tolerances, and configuration parameters.
 */
public class VQEConstants {
    
    // COBYLA optimization parameters
    public static final double COByla_TOLERANCE = 1e-3;
    public static final int COByla_MAX_ITERATIONS = 1000;
    public static final double COByla_INITIAL_STEP_SIZE = 1.0;
    
    // Simulation parameters
    public static final int DEFAULT_NUM_SHOTS = 8192;
    public static final boolean ENABLE_NOISE_MITIGATION = false;
    public static final boolean ENABLE_DEBUG = true;
    
    // Parameter management
    public static final double PARAMETER_EPSILON = 1e-8;
    public static final double MAX_PARAMETER_VALUE = 2 * Math.PI;
    public static final double MIN_PARAMETER_VALUE = -2 * Math.PI;
    
    // Random seed for reproducibility
    public static final long RANDOM_SEED = 42L;
    
    // Convergence criteria
    public static final double ENERGY_TOLERANCE = 1e-8;
    public static final double GRADIENT_TOLERANCE = 1e-6;
    public static final int MAX_CONSECUTIVE_NON_IMPROVING = 50;
    
    // Output formatting
    public static final int PARAMETER_DISPLAY_PRECISION = 6;
    public static final int ENERGY_DISPLAY_PRECISION = 8;
    
    // Hardware optimization
    public static final int MIN_SHOTS_FOR_GPU = 1000;
    public static final double GPU_SPEEDUP_THRESHOLD = 1.5;
    
    // Private constructor to prevent instantiation
    private VQEConstants() {
        throw new UnsupportedOperationException("Utility class cannot be instantiated");
    }
}