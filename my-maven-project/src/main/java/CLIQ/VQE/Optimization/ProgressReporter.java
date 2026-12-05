package CLIQ.VQE.Optimization;

import CLIQ.VQE.Utils.VQEConstants;
import CLIQ.VQE.Analysis.AnalyticalResult;

/**
 * Reports progress during VQE optimization with formatted tables and metrics.
 */
public class ProgressReporter {
    private final boolean showProgress;
    private final boolean verbose;
    private final boolean quietMode;
    private final long startTime;
    private AnalyticalResult analyticalResult;
    private int lastReportIteration;
    private double lastReportEnergy;
    
    /**
     * Create a progress reporter.
     * 
     * @param showProgress Whether to show progress table
     * @param verbose Whether to show verbose output
     */
    public ProgressReporter(boolean showProgress, boolean verbose) {
        this(showProgress, verbose, false);
    }
    
    /**
     * Create a progress reporter with quiet mode option.
     * 
     * @param showProgress Whether to show progress table
     * @param verbose Whether to show verbose output
     * @param quietMode Whether to suppress all output
     */
    public ProgressReporter(boolean showProgress, boolean verbose, boolean quietMode) {
        this.showProgress = showProgress && !quietMode;
        this.verbose = verbose && !quietMode;
        this.quietMode = quietMode;
        this.startTime = System.currentTimeMillis();
        this.lastReportIteration = 0;
        this.lastReportEnergy = Double.NaN;
    }
    
    /**
     * Report final results.
     */
    public void reportFinalResults(double finalEnergy, int totalIterations, 
                                 double finalTrustRadius, long totalTime) {
        if (!showProgress || quietMode) return;
        
        double totalSeconds = totalTime / 1000.0;
        double avgTimePerIteration = totalSeconds / totalIterations;
        
        System.out.println("\nFinal Results:");
        System.out.println("  Total iterations: " + totalIterations);
        System.out.println("  Final energy: " + String.format("%.8f", finalEnergy));
        System.out.println("  Final trust radius: " + String.format("%.6f", finalTrustRadius));
        System.out.println("  Total time: " + String.format("%.2f seconds", totalSeconds));
        System.out.println("  Average time per iteration: " + String.format("%.3f seconds", avgTimePerIteration));
        
        // Calculate final accuracy if analytical result available
        if (analyticalResult != null) {
            double accuracy = (1.0 - Math.abs(finalEnergy - analyticalResult.getGroundStateEnergy()) / 
                             Math.abs(analyticalResult.getGroundStateEnergy())) * 100.0;
            double error = Math.abs(finalEnergy - analyticalResult.getGroundStateEnergy());
            System.out.println("  Final accuracy: " + String.format("%.2f%%", accuracy));
            System.out.println("  Final error: " + String.format("%.2e", error));
        }
    }
    
    /**
     * Initialize progress reporting.
     */
    public void initialize(int numParameters, String optimizerType) {
        if (!showProgress || quietMode) return;
        
        System.out.println("\nVQE Optimization Progress");
        System.out.println("Optimizer: " + optimizerType);
        System.out.println("Parameters: " + numParameters);
        
        if (analyticalResult != null) {
            System.out.println("Target Energy: " + 
                              VQEConstants.formatEnergy(analyticalResult.getGroundStateEnergy()));
        }
        
        System.out.println();
        
        System.out.println("┌─────┬─────────────┬─────────────┬─────────────┐");
        System.out.println("│ Iter │ Energy     │ ΔEnergy    │ Convergence │");
        System.out.println("├─────┼─────────────┼─────────────┼─────────────┤");
    }
    
    /**
     * Report progress for a single iteration.
     * 
     * @param iteration Current iteration number
     * @param energy Current energy value
     * @param convergence Convergence metric
     */
    public void reportIteration(int iteration, double energy, double convergence) {
        if (!showProgress) return;
        
        // Calculate energy change
        double deltaEnergy = Double.isNaN(lastReportEnergy) ? 0.0 : energy - lastReportEnergy;
        
        // Determine if we should report this iteration
        boolean shouldReport = (iteration - lastReportIteration) >= VQEConstants.PROGRESS_UPDATE_INTERVAL ||
                             iteration == 1 || convergence < VQEConstants.DEFAULT_TOLERANCE;
        
        if (shouldReport) {
            System.out.printf("│%4d │ %10.6f │ %10.6f │ %10.2e │%n", 
                            iteration, energy, deltaEnergy, convergence);
            
            lastReportIteration = iteration;
            lastReportEnergy = energy;
        }
        
        if (verbose) {
            System.out.printf("  [VERBOSE] Iter %d: E=%.6f, conv=%.2e, ΔE=%.6f%n", 
                            iteration, energy, convergence, deltaEnergy);
        }
    }
    
    /**
     * Report comparison with analytical solution.
     * 
     * @param vqeEnergy VQE optimized energy
     */
    public void reportAnalyticalComparison(double vqeEnergy) {
        if (analyticalResult == null) {
            System.out.println("📈 No analytical solution available for comparison");
            return;
        }
        
        System.out.println(VQEConstants.SUCCESS_ANALYTICAL_COMPARISON);
        
        double exactEnergy = analyticalResult.getGroundStateEnergy();
        double error = Math.abs(vqeEnergy - exactEnergy);
        double accuracy = calculateAccuracy(vqeEnergy, exactEnergy);
        
        System.out.println("   Exact ground state: " + VQEConstants.formatEnergy(exactEnergy));
        System.out.println("   VQE result: " + VQEConstants.formatEnergy(vqeEnergy));
        System.out.println("   Error: " + VQEConstants.formatConvergence(error));
        System.out.printf("   Accuracy: %.3f%%%n", accuracy);
        
        String rating = VQEConstants.getAccuracyRating(accuracy);
        System.out.println("   Rating: " + rating);
        
        if (accuracy >= VQEConstants.EXCELLENT_ACCURACY_THRESHOLD) {
            System.out.println("   🎯 Excellent accuracy!");
        } else if (accuracy >= VQEConstants.GOOD_ACCURACY_THRESHOLD) {
            System.out.println("   ✅ Good accuracy");
        } else if (accuracy >= VQEConstants.ACCEPTABLE_ACCURACY_THRESHOLD) {
            System.out.println("   ⚠️  Acceptable accuracy");
        } else {
            System.out.println("   ❌ Poor accuracy - consider different ansatz");
        }
        
        System.out.println();
    }
    
    /**
     * Report parameter saving.
     * 
     * @param fileName Name of file where parameters were saved
     */
    public void reportParameterSaving(String fileName) {
        System.out.printf(VQEConstants.SUCCESS_PARAMETERS_SAVED + "%n", fileName);
    }
    
    /**
     * Report parameter substitution.
     */
    public void reportParameterSubstitution() {
        System.out.println(VQEConstants.PROGRESS_SUBSTITUTING);
    }
    
    /**
     * Report error during optimization.
     * 
     * @param errorMessage Error message
     */
    public void reportError(String errorMessage) {
        System.out.println("❌ VQE Error: " + errorMessage);
    }
    
    /**
     * Report warning during optimization.
     * 
     * @param warningMessage Warning message
     */
    public void reportWarning(String warningMessage) {
        System.out.println("⚠️  VQE Warning: " + warningMessage);
    }
    
    /**
     * Calculate accuracy percentage.
     */
    private double calculateAccuracy(double vqeEnergy, double exactEnergy) {
        if (exactEnergy == 0.0) return 0.0;
        
        double relativeError = Math.abs(vqeEnergy - exactEnergy) / Math.abs(exactEnergy);
        return (1.0 - relativeError) * 100.0;
    }
    
    /**
     * Get elapsed time since start.
     */
    public long getElapsedTimeMs() {
        return System.currentTimeMillis() - startTime;
    }
    
    /**
     * Report convergence.
     */
    public void reportConvergence(int iteration, String reason, double energy, double trustRadius) {
        if (!showProgress || quietMode) return;
        
        long currentTime = System.currentTimeMillis();
        double elapsedSeconds = (currentTime - startTime) / 1000.0;
        
        System.out.println("\nConvergence achieved:");
        System.out.println("  Iteration: " + iteration);
        System.out.println("  Reason: " + reason);
        System.out.println("  Final energy: " + String.format("%.8f", energy));
        System.out.println("  Final trust radius: " + String.format("%.6f", trustRadius));
        System.out.println("  Elapsed time: " + String.format("%.2f seconds", elapsedSeconds));
        
        // Calculate accuracy if analytical result available
        if (analyticalResult != null) {
            double accuracy = (1.0 - Math.abs(energy - analyticalResult.getGroundStateEnergy()) / 
                             Math.abs(analyticalResult.getGroundStateEnergy())) * 100.0;
            double error = Math.abs(energy - analyticalResult.getGroundStateEnergy());
            System.out.println("  Final accuracy: " + String.format("%.2f%%", accuracy));
            System.out.println("  Final error: " + String.format("%.2e", error));
        }
    }
    
    /**
     * Reset the progress reporter.
     */
    public void reset() {
        this.lastReportIteration = 0;
        this.lastReportEnergy = Double.NaN;
    }
    
    /**
     * Check if quiet mode is enabled.
     */
    public boolean isQuietMode() {
        return quietMode;
    }
}