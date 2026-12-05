package CLIQ.VQE.Utils;

/**
 * Constants and default values for VQE implementation.
 */
public class VQEConstants {
    
    // Optimization defaults
    public static final double DEFAULT_TOLERANCE = 1e-6;
    public static final int DEFAULT_MAX_ITERATIONS = 100;
    public static final String DEFAULT_OPTIMIZER = "COBYLA";
    public static final String DEFAULT_INITIALIZATION = "zeros";

    public static final boolean DEFAULT_PROGRESS_ENABLED = true;
    public static final boolean DEFAULT_VERBOSE_ENABLED = false;
    public static final int DEFAULT_SHOTS = 1000;
    public static final int DEFAULT_NUM_SHOTS = 1000;
    public static final boolean ENABLE_NOISE_MITIGATION = false;
    public static final long RANDOM_SEED = 42L;
    
    // COBYLA specific defaults
    public static final double COBYLA_DEFAULT_RHO_END = 1e-6;
    public static final int COBYLA_MAX_EVALUATIONS = 1000;
    public static final double COBYLA_DEFAULT_ALPHA = 1.0;
    public static final double COByla_INITIAL_STEP_SIZE = 1.0;  // Increased for better exploration
    public static final double COByla_TOLERANCE = 1e-4;         // Relaxed to allow more iterations
    public static final int COByla_MAX_ITERATIONS = 500;
    public static final double PARAMETER_EPSILON = 1e-8;
    
    // Parameter bounds
    public static final double DEFAULT_PARAM_MIN = 0.0;
    public static final double DEFAULT_PARAM_MAX = 2.0 * Math.PI;
    public static final double PARAM_EPSILON = 1e-10;
    
    // Convergence criteria
    public static final double CONVERGENCE_ENERGY_TOLERANCE = 1e-8;
    public static final double CONVERGENCE_PARAMETER_TOLERANCE = 1e-6;
    public static final int CONVERGENCE_STAGNATION_COUNT = 10;
    
    // Progress reporting
    public static final int PROGRESS_UPDATE_INTERVAL = 1;
    public static final int PROGRESS_TABLE_WIDTH = 60;
    public static final String PROGRESS_HEADER_FORMAT = "┌─────┬─────────────┬─────────────┬─────────────┐";
    public static final String PROGRESS_ROW_FORMAT = "│%4d │ %10.6f │ %10.6f │ %10.2e │%n";
    public static final String PROGRESS_FOOTER_FORMAT = "└─────┴─────────────┴─────────────┴─────────────┘";
    

    
    // File I/O
    public static final String DEFAULT_PARAMETER_FILE = "vqe_parameters.json";
    public static final String PARAMETER_FILE_EXTENSION = ".json";
    public static final String ANALYTICAL_SOLUTION_PREFIX = "analytical_";
    
    // Performance thresholds
    public static final long FAST_OPTIMIZATION_MS = 1000;      // < 1 second
    public static final long MEDIUM_OPTIMIZATION_MS = 10000;   // < 10 seconds
    public static final long SLOW_OPTIMIZATION_MS = 60000;     // < 1 minute
    
    // Accuracy thresholds
    public static final double EXCELLENT_ACCURACY_THRESHOLD = 99.9;  // > 99.9%
    public static final double GOOD_ACCURACY_THRESHOLD = 99.0;         // > 99.0%
    public static final double ACCEPTABLE_ACCURACY_THRESHOLD = 95.0;   // > 95.0%
    
    // Hamiltonian validation
    public static final int MAX_QUBITS_SUPPORTED = 20;
    public static final int MAX_HAMILTONIAN_TERMS = 1000;
    public static final double MIN_COEFFICIENT = -1e6;
    public static final double MAX_COEFFICIENT = 1e6;
    
    // Mathematical constants
    public static final double PI = Math.PI;
    public static final double TWO_PI = 2.0 * Math.PI;
    public static final double PI_OVER_2 = Math.PI / 2.0;
    public static final double PI_OVER_4 = Math.PI / 4.0;
    
    // Error messages
    public static final String ERROR_NO_HAMILTONIAN = "No Hamiltonian defined. Use DEFINE ham = \"...\"";
    public static final String ERROR_NO_PARAMETERS = "No parameters found. Use gates with @ markers like Rx(@)";
    public static final String ERROR_INVALID_QUBITS = "Invalid qubit count in Hamiltonian";
    public static final String ERROR_OPTIMIZATION_FAILED = "VQE optimization failed to converge";

    
    // Success messages

    public static final String SUCCESS_OPTIMIZATION_COMPLETE = "✅ Optimization Complete!";
    public static final String SUCCESS_CONVERGED = "🎯 Converged!";
    public static final String SUCCESS_PARAMETERS_SAVED = "💾 Parameters saved to: %s";
    public static final String SUCCESS_ANALYTICAL_COMPARISON = "📈 Accuracy Analysis:";
    
    // Progress indicators
    public static final String PROGRESS_CALCULATING_QUBITS = "📊 Calculating qubits from Hamiltonian: %d qubits detected";
    public static final String PROGRESS_ANALYTICAL_SOLUTION = "🧮 Computing analytical solution for comparison...";

    public static final String PROGRESS_SUBSTITUTING = "🔄 Substituting optimized parameters into circuit...";
    
    // Private constructor to prevent instantiation
    private VQEConstants() {
        throw new AssertionError("VQEConstants should not be instantiated");
    }
    
    /**
     * Get performance category based on execution time.
     */
    public static String getPerformanceCategory(long timeMs) {
        if (timeMs < FAST_OPTIMIZATION_MS) {
            return "Fast";
        } else if (timeMs < MEDIUM_OPTIMIZATION_MS) {
            return "Medium";
        } else if (timeMs < SLOW_OPTIMIZATION_MS) {
            return "Slow";
        } else {
            return "Very Slow";
        }
    }
    
    /**
     * Get accuracy rating based on percentage.
     */
    public static String getAccuracyRating(double accuracyPercent) {
        if (accuracyPercent >= EXCELLENT_ACCURACY_THRESHOLD) {
            return "Excellent (>99.9%)";
        } else if (accuracyPercent >= GOOD_ACCURACY_THRESHOLD) {
            return "Good (>99.0%)";
        } else if (accuracyPercent >= ACCEPTABLE_ACCURACY_THRESHOLD) {
            return "Acceptable (>95.0%)";
        } else {
            return "Poor (<95.0%)";
        }
    }
    
    /**
     * Format time in human-readable format.
     */
    public static String formatTime(long timeMs) {
        if (timeMs < 1000) {
            return timeMs + "ms";
        } else if (timeMs < 60000) {
            return String.format("%.2fs", timeMs / 1000.0);
        } else {
            return String.format("%.1fmin", timeMs / 60000.0);
        }
    }
    
    /**
     * Format energy with appropriate precision.
     */
    public static String formatEnergy(double energy) {
        if (Math.abs(energy) < 1e-6) {
            return String.format("%.2e", energy);
        } else if (Math.abs(energy) < 1e-3) {
            return String.format("%.6f", energy);
        } else {
            return String.format("%.6f", energy);
        }
    }
    
    /**
     * Format convergence metric.
     */
    public static String formatConvergence(double convergence) {
        if (convergence < 1e-10) {
            return String.format("%.2e", convergence);
        } else if (convergence < 1e-6) {
            return String.format("%.2e", convergence);
        } else {
            return String.format("%.6f", convergence);
        }
    }
}