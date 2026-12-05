package CLIQ.VQE.Debugging;

import CLIQ.VQE.Utils.VQEConstants;
import CLIQ.VQE.Core.VQEExecutorEnhanced;

import java.io.FileWriter;
import java.io.IOException;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;
import java.util.Map;

/**
 * Comprehensive debug logger for VQE optimization.
 * Provides detailed iteration-by-iteration logging and analysis.
 */
public class VQEDebugLogger {
    
    private final boolean debugMode;
    private final String outputPath;
    private final List<String> debugLog;
    
    private void log(String message) {
        if (debugMode) {
            debugLog.add(message);
            System.out.println(message);
        }
    }
    
    // Data collection for analysis
    private int parameterCount;
    private int iterationCount;
    private int convergenceCount;
    private List<Double> energyHistory;
    private List<Double> parameterChangeHistory;
    
    public VQEDebugLogger(boolean debugMode, String outputPath) {
        this.debugMode = debugMode;
        this.outputPath = outputPath;
        this.debugLog = new ArrayList<>();
        this.energyHistory = new ArrayList<>();
        this.parameterChangeHistory = new ArrayList<>();
        this.parameterCount = 0;
        this.iterationCount = 0;
        this.convergenceCount = 0;
    }
    
    /**
     * Logs debug configuration information.
     */
    public void logDebugConfiguration(Object hamiltonian, Object circuit, Object optimizer, Object calculator) {
        if (!debugMode) return;
        
        // log("=== VQE Debug Configuration ===");
        // // log("Debug mode: " + debugMode);
        // log("Output file: " + outputPath);
        // log("Timestamp: " + new SimpleDateFormat("yyyy-MM-dd HH:mm:ss").format(new Date()));
        log("");
        
        try {
            // log("Hamiltonian: " + hamiltonian.toString());
            // log("Circuit: " + circuit.toString());
            
            if (calculator != null) {
                // log("Calculator shots: " + VQEConstants.DEFAULT_NUM_SHOTS);
                // log("Noise mitigation: " + VQEConstants.ENABLE_NOISE_MITIGATION);
            }
            
            if (optimizer != null) {
                log("Optimizer: COBYLA");
                log("Tolerance: " + VQEConstants.COByla_TOLERANCE);
                log("Max iterations: " + VQEConstants.COByla_MAX_ITERATIONS);
                log("Initial step size: " + VQEConstants.COByla_INITIAL_STEP_SIZE);
            }
            
        } catch (Exception e) {
            log("Error logging configuration: " + e.getMessage());
        }
        
        log("========================================");
        saveDebugLog();
    }
    
    /**
     * Logs parameter initialization details.
     */
    public void logParameterInitialization(double[] parameters) {
        if (!debugMode) return;
        
        parameterCount = parameters.length;
        
        log("=== Parameter Initialization ===");
        log("Parameter count: " + parameterCount);
        log("Initial parameters: " + formatParameters(parameters));
        log("");
    }
    
    /**
     * Logs analytical solution details.
     */
    public void logAnalyticalSolution(double analyticalEnergy) {
        if (!debugMode) return;
        
        log("=== Analytical Solution ===");
        log("Analytical energy: " + String.format("%.8f", analyticalEnergy));
        log("");
    }
    
    /**
     * Logs the start of an iteration.
     */
    public void logIterationStart(int iteration, double[] parameters) {
        if (!debugMode) return;
        
        iterationCount++;
        
        // log("=== Iteration " + iteration + " Start ===");
        // log("Parameters: " + formatParameters(parameters));
        log("");
    }
    
    /**
     * Logs detailed iteration results.
     */
    public void logIterationDetails(Object iterationResult, double energyImprovement, 
            double parameterChange, double bestEnergy, int stagnationCount) {
        if (!debugMode) return;
        
        energyHistory.add((Double) ((VQEExecutorEnhanced.VQEIterationResult) iterationResult).getEnergy());
        parameterChangeHistory.add(parameterChange);
        
        log("=== Iteration " + ((VQEExecutorEnhanced.VQEIterationResult) iterationResult).getIteration() + " Results ===");
        
        VQEExecutorEnhanced.VQEIterationResult result = (VQEExecutorEnhanced.VQEIterationResult) iterationResult;
        
        log("Energy: " + String.format("%.8f", result.getEnergy()));
        log("Total expectation: " + String.format("%.8f", result.getTotalExpectation()));
        log("Energy improvement: " + String.format("%+.6f", energyImprovement));
        log("Parameter change: " + String.format("%.6f", parameterChange));
        log("Trust radius: " + String.format("%.6f", result.getTrustRadius()));
        log("Converged: " + result.isConverged());
        log("Stagnation count: " + stagnationCount);
        log("Best energy so far: " + String.format("%.8f", bestEnergy));
        
        // Log term expectations
        Map<String, Double> termExpectations = result.getTermExpectations();
        if (termExpectations != null && !termExpectations.isEmpty()) {
            log("Term expectations:");
            for (Map.Entry<String, Double> entry : termExpectations.entrySet()) {
                log("  " + entry.getKey() + ": " + String.format("%.6f", entry.getValue()));
            }
        }
        
        log("Execution time: " + result.getExecutionTime() + " ms");
        log("");
        
        if (result.isConverged()) {
            convergenceCount++;
        }
    }
    
    /**
     * Logs calculation errors.
     */
    public void logCalculationError(Exception e) {
        if (!debugMode) return;
        
        log("=== Calculation Error ===");
        log("Error: " + e.getMessage());
        log("Stack trace: " + getStackTrace(e));
        log("");
    }
    
    /**
     * Logs optimization summary.
     */
    public void logOptimizationSummary(Object results, String finalCircuit) {
        if (!debugMode) return;
        
        VQEExecutorEnhanced.VQEExecutionResults vqeResults = (VQEExecutorEnhanced.VQEExecutionResults) results;
        
        log("=== Optimization Summary ===");
        log("Total iterations: " + vqeResults.getNumIterations());
        log("Converged: " + vqeResults.isConverged());
        log("Final energy: " + String.format("%.8f", vqeResults.getOptimizedEnergy()));
        log("Analytical energy: " + String.format("%.8f", vqeResults.getAnalyticalEnergy()));
        log("Absolute error: " + String.format("%.6f", vqeResults.getError()));
        log("Relative error: " + String.format("%.2f%%", vqeResults.getError() / Math.abs(vqeResults.getAnalyticalEnergy()) * 100));
        log("Accuracy: " + String.format("%.1f%%", vqeResults.getAccuracyPercent()));
        log("Execution time: " + vqeResults.getExecutionTime() + " ms");
        log("Convergence rate: " + String.format("%.1f%%", (double) convergenceCount / iterationCount * 100));
        log("");
        
        // Energy statistics
        if (!energyHistory.isEmpty()) {
            log("Energy Statistics:");
            log("  Initial energy: " + String.format("%.6f", energyHistory.get(0)));
            log("  Best energy: " + String.format("%.6f", vqeResults.getOptimizedEnergy()));
            log("  Energy reduction: " + String.format("%.6f", energyHistory.get(0) - vqeResults.getOptimizedEnergy()));
            
            if (energyHistory.size() > 1) {
                double totalImprovement = energyHistory.get(0) - vqeResults.getOptimizedEnergy();
                log("  Total improvement: " + String.format("%.6f", totalImprovement));
                log("  Average per iteration: " + String.format("%.6f", totalImprovement / (energyHistory.size() - 1)));
            }
        }
        
        // Parameter change statistics
        if (!parameterChangeHistory.isEmpty()) {
            // log("Parameter Change Statistics:");
            // log("  Average change: " + String.format("%.6f", calculateAverage(parameterChangeHistory)));
            // log("  Maximum change: " + String.format("%.6f", calculateMaximum(parameterChangeHistory)));
            // log("  Final parameters: " + formatParameters(vqeResults.getOptimizedParameters()));
        }
        
        // log("Final circuit:");
        // log(finalCircuit);
        // log("========================================");
        
        saveDebugLog();
    }
    
    /**
     * Formats parameters for display.
     */
    private String formatParameters(double[] parameters) {
        StringBuilder sb = new StringBuilder("[");
        for (int i = 0; i < parameters.length; i++) {
            if (i > 0) sb.append(", ");
            sb.append(String.format("%.4f", parameters[i]));
        }
        sb.append("]");
        return sb.toString();
    }
    
    /**
     * Calculates average of a list of doubles.
     */
    private double calculateAverage(List<Double> values) {
        if (values.isEmpty()) return 0.0;
        
        double sum = 0.0;
        for (Double value : values) {
            sum += value;
        }
        return sum / values.size();
    }
    
    /**
     * Calculates maximum of a list of doubles.
     */
    private double calculateMaximum(List<Double> values) {
        if (values.isEmpty()) return 0.0;
        
        double max = Double.MIN_VALUE;
        for (Double value : values) {
            max = Math.max(max, value);
        }
        return max;
    }
    
    /**
     * Gets stack trace as string.
     */
    private String getStackTrace(Exception e) {
        StringBuilder sb = new StringBuilder();
        for (StackTraceElement element : e.getStackTrace()) {
            sb.append(element.toString()).append("\\n");
        }
        return sb.toString();
    }
    
    /**
     * Saves debug log to file.
     */
    private void saveDebugLog() {
        if (!debugMode) return;
        
        try {
            String filename = outputPath.replace(".json", "_debug.txt");
            FileWriter writer = new FileWriter(filename);
            
            for (String entry : debugLog) {
                writer.write(entry + "\\n");
            }
            
            writer.close();
            System.out.println("Debug log saved to: " + filename);
            
        } catch (IOException e) {
            System.err.println("Failed to save debug log: " + e.getMessage());
        }
    }
}