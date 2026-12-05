package CLIQ.VQE.Utils;

/**
 * Reports progress during VQE optimization.
 * Provides formatted output for optimization iterations.
 */
public class ProgressReporter {
    
    private final int reportFrequency;
    private long startTime;
    private int lastReportedIteration;
    
    /**
     * Creates a new progress reporter.
     */
    public ProgressReporter() {
        this(10); // Report every 10 iterations by default
    }
    
    /**
     * Creates a new progress reporter with custom frequency.
     * 
     * @param reportFrequency Report every N iterations
     */
    public ProgressReporter(int reportFrequency) {
        this.reportFrequency = reportFrequency;
        this.startTime = System.currentTimeMillis();
        this.lastReportedIteration = 0;
    }
    
    /**
     * Reports progress for current iteration.
     * 
     * @param iteration Current iteration number
     * @param maxIterations Maximum number of iterations
     * @param currentValue Current objective function value
     * @param parameters Current parameter values
     * @param trustRadius Current trust region radius
     */
    public void reportProgress(int iteration, int maxIterations, double currentValue, 
            double[] parameters, double trustRadius) {
        
        // Only report at specified frequency or on final iteration
        if (iteration % reportFrequency != 0 && iteration != maxIterations) {
            return;
        }
        
        // Calculate progress percentage
        double progress = (double) iteration / maxIterations * 100.0;
        
        // Calculate elapsed time
        long currentTime = System.currentTimeMillis();
        long elapsedMs = currentTime - startTime;
        double elapsedSeconds = elapsedMs / 1000.0;
        
        // Estimate remaining time
        double estimatedTotalSeconds = elapsedSeconds * maxIterations / iteration;
        double remainingSeconds = estimatedTotalSeconds - elapsedSeconds;
        
        // Format parameters for display
        String paramStr = formatParameters(parameters);
        
        // Report progress (compact format)
        System.out.printf("Iter %4d/%4d (%3.0f%%) | E: %10.6f | Δ: %8.6f | t: %5.1fs",
            iteration, maxIterations, progress, currentValue, 
            currentValue - (lastReportedIteration > 0 ? valueHistory.get(lastReportedIteration - 1) : currentValue),
            elapsedSeconds);
        
        lastReportedIteration = iteration;
    }
    
    /**
     * Reports final optimization results.
     * 
     * @param finalValue Final objective function value
     * @param finalParameters Final parameter values
     * @param totalIterations Total iterations performed
     */
    public void reportFinalResults(double finalValue, double[] finalParameters, int totalIterations) {
        long totalTime = System.currentTimeMillis() - startTime;
        double totalSeconds = totalTime / 1000.0;
        
        System.out.printf("=== Complete === %d iters | Final E: %.8f | Time: %.2fs | Avg: %.1fms/iter%n",
            totalIterations, finalValue, totalSeconds, 
            (totalSeconds * 1000) / totalIterations);
    }
    
    /**
     * Reports convergence achievement.
     * 
     * @param iteration Iteration where convergence was achieved
     * @param reason Reason for convergence
     */
    public void reportConvergence(int iteration, String reason) {
        long elapsedMs = System.currentTimeMillis() - startTime;
        double elapsedSeconds = elapsedMs / 1000.0;
        
        System.out.printf("%nConvergence achieved at iteration %d (%.2f seconds): %s%n",
            iteration, elapsedSeconds, reason);
    }
    
    /**
     * Reports warning or error conditions.
     * 
     * @param level Warning level ("WARNING" or "ERROR")
     * @param message Warning message
     */
    public void reportWarning(String level, String message) {
        System.out.println(level + ": " + message);
    }
    
    /**
     * Formats parameter array for display.
     * 
     * @param parameters Parameters to format
     * @return Formatted parameter string
     */
    private String formatParameters(double[] parameters) {
        if (parameters == null || parameters.length == 0) {
            return "[]";
        }
        
        StringBuilder sb = new StringBuilder("[");
        for (int i = 0; i < Math.min(parameters.length, 5); i++) {
            if (i > 0) sb.append(", ");
            sb.append(String.format("%.4f", parameters[i]));
        }
        
        if (parameters.length > 5) {
            sb.append(", ... (").append(parameters.length - 5).append(" more)");
        }
        
        sb.append("]");
        return sb.toString();
    }
    
    /**
     * Resets the progress reporter.
     */
    public void reset() {
        this.startTime = System.currentTimeMillis();
        this.lastReportedIteration = 0;
    }
}