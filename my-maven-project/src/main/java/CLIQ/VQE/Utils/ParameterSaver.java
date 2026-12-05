package CLIQ.VQE.Utils;

import CLIQ.VQE.Core.VQEExecutor;
import CLIQ.VQE.Core.VQEExecutor.VQEResults;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;

import java.io.FileWriter;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Enhanced parameter saving system for VQE results.
 * Supports multiple output formats and comprehensive result tracking.
 */
public class ParameterSaver {
    
    private final String outputPath;
    private final Gson gson;
    private final List<VQEResultHistory> resultHistory;
    private final List<IterationData> iterationHistory;
    private boolean iterativeMode = false;
    private VQEExecutor.VQEResults finalResults;
    private String hamiltonian;
    private String circuitTemplate;
    
    /**
     * Creates a new parameter saver with specified output path.
     */
    public ParameterSaver(String outputPath) {
        this.outputPath = outputPath;
        this.gson = new GsonBuilder()
            .setPrettyPrinting()
            .setDateFormat("yyyy-MM-dd HH:mm:ss")
            .create();
        this.resultHistory = new ArrayList<>();
        this.iterationHistory = new ArrayList<>();
    }
    
    /**
     * Enables iterative mode for saving results after each iteration.
     */
    public void enableIterativeMode(String hamiltonian, String circuitTemplate) {
        this.iterativeMode = true;
        this.hamiltonian = hamiltonian;
        this.circuitTemplate = circuitTemplate;
        this.iterationHistory.clear();
    }
    
    /**
     * Saves iteration data during optimization.
     */
    public void saveIteration(int iteration, double energy, double[] parameters, 
                             double trustRadius, long executionTimeMs) {
        if (!iterativeMode) return;
        
        IterationData data = new IterationData(iteration, energy, parameters, 
                                             trustRadius, System.currentTimeMillis(), executionTimeMs);
        iterationHistory.add(data);
        
        // Save updated JSON file with current iteration data
        saveIterativeResults();
    }
    
    /**
     * Data structure for individual iteration results.
     */
    public static class IterationData {
        private final int iteration;
        private final double energy;
        private final double[] parameters;
        private final double trustRadius;
        private final long timestamp;
        private final double executionTimeMs;
        
        public IterationData(int iteration, double energy, double[] parameters, 
                            double trustRadius, long timestamp, double executionTimeMs) {
            this.iteration = iteration;
            this.energy = energy;
            this.parameters = parameters.clone();
            this.trustRadius = trustRadius;
            this.timestamp = timestamp;
            this.executionTimeMs = executionTimeMs;
        }
        
        // Getters
        public int getIteration() { return iteration; }
        public double getEnergy() { return energy; }
        public double[] getParameters() { return parameters.clone(); }
        public double getTrustRadius() { return trustRadius; }
        public long getTimestamp() { return timestamp; }
        public double getExecutionTimeMs() { return executionTimeMs; }
    }
    
    /**
     * Saves VQE results to JSON file with comprehensive information.
     */
    public void saveResults(VQEResults results, String hamiltonian, String circuitTemplate) {
        this.finalResults = results;
        this.hamiltonian = hamiltonian;
        this.circuitTemplate = circuitTemplate;
        
        try {
            // Create output directory if it doesn't exist
            Path outputPath = Paths.get(this.outputPath);
            Path parentDir = outputPath.getParent();
            if (parentDir != null && !Files.exists(parentDir)) {
                Files.createDirectories(parentDir);
            }
            
            // Create comprehensive result object
            JsonObject resultJson = createComprehensiveResult(results, hamiltonian, circuitTemplate);
            
            // Write to file
            try (FileWriter writer = new FileWriter(this.outputPath)) {
                gson.toJson(resultJson, writer);
            }
            
            // Add to history
            resultHistory.add(new VQEResultHistory(results, hamiltonian, circuitTemplate));
            
            if (!iterativeMode) {
                System.out.println("Results saved to: " + this.outputPath);
                // Also save summary to console
                printResultSummary(results);
            }
            
        } catch (IOException e) {
            System.err.println("Failed to save results: " + e.getMessage());
        }
    }
    
    /**
     * Saves iterative results during optimization.
     */
    private void saveIterativeResults() {
        try {
            // Create output directory if it doesn't exist
            Path outputPath = Paths.get(this.outputPath);
            Path parentDir = outputPath.getParent();
            if (parentDir != null && !Files.exists(parentDir)) {
                Files.createDirectories(parentDir);
            }
            
            // Create iterative result object
            JsonObject resultJson = createIterativeResult();
            
            // Write to file
            try (FileWriter writer = new FileWriter(this.outputPath)) {
                gson.toJson(resultJson, writer);
            }
            
        } catch (IOException e) {
            System.err.println("Failed to save iterative results: " + e.getMessage());
        }
    }
    
    /**
     * Creates JSON result object for iterative saving.
     */
    private JsonObject createIterativeResult() {
        JsonObject root = new JsonObject();
        
        // Metadata
        JsonObject metadata = new JsonObject();
        metadata.addProperty("timestamp", LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME));
        metadata.addProperty("version", "CLIQ VQE 1.0 (Iterative)");
        metadata.addProperty("status", "in_progress");
        root.add("metadata", metadata);
        
        // Problem Definition
        JsonObject problem = new JsonObject();
        problem.addProperty("hamiltonian", hamiltonian);
        problem.addProperty("circuit_template", circuitTemplate);
        root.add("problem", problem);
        
        // Iteration History
        JsonArray iterationsArray = new JsonArray();
        for (IterationData iteration : iterationHistory) {
            JsonObject iterObj = new JsonObject();
            iterObj.addProperty("iteration", iteration.getIteration());
            iterObj.addProperty("energy", iteration.getEnergy());
            iterObj.addProperty("trust_radius", iteration.getTrustRadius());
            iterObj.addProperty("timestamp", iteration.getTimestamp());
            iterObj.addProperty("execution_time_ms", iteration.getExecutionTimeMs());
            
            // Add parameters
            JsonArray paramArray = new JsonArray();
            double[] params = iteration.getParameters();
            for (double param : params) {
                paramArray.add(param);
            }
            iterObj.add("parameters", paramArray);
            
            iterationsArray.add(iterObj);
        }
        root.add("iterations", iterationsArray);
        
        // Current Status
        JsonObject status = new JsonObject();
        if (!iterationHistory.isEmpty()) {
            IterationData latest = iterationHistory.get(iterationHistory.size() - 1);
            status.addProperty("current_iteration", latest.getIteration());
            status.addProperty("current_energy", latest.getEnergy());
            status.addProperty("total_iterations", iterationHistory.size());
            
            // Calculate improvement
            if (iterationHistory.size() > 1) {
                IterationData first = iterationHistory.get(0);
                double improvement = first.getEnergy() - latest.getEnergy();
                status.addProperty("total_improvement", improvement);
                status.addProperty("improvement_percent", (improvement / Math.abs(first.getEnergy())) * 100);
            }
        }
        root.add("status", status);
        
        return root;
    }
    
    /**
     * Creates comprehensive JSON result object.
     */
    private JsonObject createComprehensiveResult(VQEResults results, String hamiltonian, String circuitTemplate) {
        JsonObject root = new JsonObject();
        
        // Metadata
        JsonObject metadata = new JsonObject();
        metadata.addProperty("timestamp", LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME));
        metadata.addProperty("version", "CLIQ VQE 1.0");
        metadata.addProperty("author", "CLIQ VQE System");
        root.add("metadata", metadata);
        
        // VQE Results
        JsonObject vqeResults = new JsonObject();
        vqeResults.addProperty("optimized_energy", results.getOptimizedEnergy());
        vqeResults.addProperty("analytical_energy", results.getAnalyticalEnergy());
        vqeResults.addProperty("absolute_error", results.getError());
        vqeResults.addProperty("relative_error_percent", (results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100));
        vqeResults.addProperty("accuracy_percent", results.getAccuracyPercent());
        vqeResults.addProperty("execution_time_ms", results.getExecutionTime());
        vqeResults.addProperty("execution_time_seconds", results.getExecutionTime() / 1000.0);
        vqeResults.addProperty("num_iterations", results.getNumIterations());
        root.add("vqe_results", vqeResults);
        
        // Parameters
        JsonObject parameters = new JsonObject();
        parameters.addProperty("num_parameters", results.getOptimizedParameters().length);
        
        JsonArray parameterArray = new JsonArray();
        for (int i = 0; i < results.getOptimizedParameters().length; i++) {
            JsonObject param = new JsonObject();
            param.addProperty("index", i);
            param.addProperty("name", "theta_" + i);
            param.addProperty("value", results.getOptimizedParameters()[i]);
            param.addProperty("value_degrees", Math.toDegrees(results.getOptimizedParameters()[i]));
            parameterArray.add(param);
        }
        parameters.add("optimized_parameters", parameterArray);
        root.add("parameters", parameters);
        
        // Problem Definition
        JsonObject problem = new JsonObject();
        problem.addProperty("hamiltonian", hamiltonian);
        problem.addProperty("circuit_template", circuitTemplate);
        problem.addProperty("final_circuit", results.getFinalCircuit());
        
        // Extract problem statistics
        JsonObject problemStats = extractProblemStatistics(hamiltonian, circuitTemplate);
        problem.add("statistics", problemStats);
        root.add("problem", problem);
        
        // Performance Metrics
        JsonObject performance = new JsonObject();
        performance.addProperty("convergence_achieved", results.getError() < 1e-6);
        performance.addProperty("optimization_success", results.getOptimizedEnergy() < Double.MAX_VALUE);
        performance.addProperty("memory_efficient", results.getExecutionTime() < 30000); // Less than 30 seconds
        
        // Calculate performance score
        double performanceScore = calculatePerformanceScore(results);
        performance.addProperty("performance_score", performanceScore);
        performance.addProperty("performance_grade", getPerformanceGrade(performanceScore));
        root.add("performance", performance);
        
        // Hardware Information
        JsonObject hardware = new JsonObject();
        hardware.addProperty("cpu_cores", Runtime.getRuntime().availableProcessors());
        hardware.addProperty("total_memory_gb", Runtime.getRuntime().totalMemory() / (1024.0 * 1024.0 * 1024.0));

        hardware.addProperty("estimated_speedup", 1.0);
        root.add("hardware", hardware);
        
        // Optimization History (if available)
        if (!resultHistory.isEmpty()) {
            JsonArray historyArray = new JsonArray();
            for (VQEResultHistory history : resultHistory) {
                JsonObject historyObj = new JsonObject();
                historyObj.addProperty("timestamp", history.getTimestamp());
                historyObj.addProperty("energy", history.getEnergy());
                historyObj.addProperty("error", history.getError());
                historyArray.add(historyObj);
            }
            root.add("optimization_history", historyArray);
        }
        
        // Iteration History (if available from iterative mode)
        if (!iterationHistory.isEmpty()) {
            JsonArray iterationsArray = new JsonArray();
            for (IterationData iteration : iterationHistory) {
                JsonObject iterObj = new JsonObject();
                iterObj.addProperty("iteration", iteration.getIteration());
                iterObj.addProperty("energy", iteration.getEnergy());
                iterObj.addProperty("trust_radius", iteration.getTrustRadius());
                iterObj.addProperty("timestamp", iteration.getTimestamp());
                iterObj.addProperty("execution_time_ms", iteration.getExecutionTimeMs());
                
                // Add parameters
                JsonArray paramArray = new JsonArray();
                double[] params = iteration.getParameters();
                for (double param : params) {
                    paramArray.add(param);
                }
                iterObj.add("parameters", paramArray);
                
                iterationsArray.add(iterObj);
            }
            root.add("iteration_history", iterationsArray);
        }
        
        return root;
    }
    
    /**
     * Extracts problem statistics from Hamiltonian and circuit.
     */
    private JsonObject extractProblemStatistics(String hamiltonian, String circuitTemplate) {
        JsonObject stats = new JsonObject();
        
        // Hamiltonian statistics
        String[] terms = hamiltonian.split("\\+");
        stats.addProperty("num_hamiltonian_terms", terms.length);
        
        // Count qubits from Hamiltonian
        int maxQubit = -1;
        for (String term : terms) {
            String trimmed = term.trim();
            if (trimmed.contains("Z") || trimmed.contains("X") || trimmed.contains("Y")) {
                // Extract qubit number
                for (int i = 0; i < trimmed.length(); i++) {
                    char c = trimmed.charAt(i);
                    if (Character.isDigit(c)) {
                        maxQubit = Math.max(maxQubit, Character.getNumericValue(c));
                    }
                }
            }
        }
        stats.addProperty("num_qubits_hamiltonian", maxQubit + 1);
        
        // Circuit statistics
        String[] lines = circuitTemplate.split("\n");
        int gateCount = 0;
        int parametricGateCount = 0;
        
        for (String line : lines) {
            line = line.trim();
            if (!line.isEmpty() && !line.startsWith("#")) {
                gateCount++;
                if (line.contains("@")) {
                    parametricGateCount++;
                }
            }
        }
        
        stats.addProperty("num_gates", gateCount);
        stats.addProperty("num_parametric_gates", parametricGateCount);
        stats.addProperty("circuit_depth", estimateCircuitDepth(circuitTemplate));
        
        return stats;
    }
    
    /**
     * Estimates circuit depth.
     */
    private int estimateCircuitDepth(String circuitTemplate) {
        String[] lines = circuitTemplate.split("\n");
        int depth = 0;
        
        for (String line : lines) {
            line = line.trim();
            if (!line.isEmpty() && !line.startsWith("#") && !line.contains("VQE")) {
                depth++;
            }
        }
        
        return depth;
    }
    
    /**
     * Calculates performance score (0-100).
     */
    private double calculatePerformanceScore(VQEResults results) {
        double score = 100.0;
        
        // Accuracy component (50% of score)
        double accuracyScore = results.getAccuracyPercent();
        score = score * 0.5 + accuracyScore * 0.5;
        
        // Time component (30% of score)
        double timeScore = Math.max(0, 100 - (results.getExecutionTime() / 1000.0)); // Deduct 1 point per second
        score = score * 0.7 + timeScore * 0.3;
        
        // Convergence component (20% of score)
        double convergenceScore = results.getError() < 1e-6 ? 100 : Math.max(0, 100 - Math.log10(results.getError()) * 10);
        score = score * 0.8 + convergenceScore * 0.2;
        
        return Math.max(0, Math.min(100, score));
    }
    
    /**
     * Gets performance grade from score.
     */
    private String getPerformanceGrade(double score) {
        if (score >= 95) return "A+";
        if (score >= 90) return "A";
        if (score >= 85) return "A-";
        if (score >= 80) return "B+";
        if (score >= 75) return "B";
        if (score >= 70) return "B-";
        if (score >= 65) return "C+";
        if (score >= 60) return "C";
        if (score >= 55) return "C-";
        if (score >= 50) return "D";
        return "F";
    }
    
    /**
     * Prints result summary to console.
     */
    private void printResultSummary(VQEResults results) {
        System.out.println("\n=== VQE Result Summary ===");
        System.out.println("Optimized Energy: " + String.format("%.8f", results.getOptimizedEnergy()));
        System.out.println("Analytical Energy: " + String.format("%.8f", results.getAnalyticalEnergy()));
        System.out.println("Absolute Error: " + String.format("%.2e", results.getError()));
        System.out.println("Accuracy: " + String.format("%.2f%%", results.getAccuracyPercent()));
        System.out.println("Execution Time: " + String.format("%.2f seconds", results.getExecutionTime() / 1000.0));
        System.out.println("Performance Score: " + String.format("%.1f (%s)", 
            calculatePerformanceScore(results), getPerformanceGrade(calculatePerformanceScore(results))));
        System.out.println("==========================");
    }
    
    /**
     * Exports results to CSV format for analysis.
     */
    public void exportToCSV(String csvPath) {
        try (FileWriter writer = new FileWriter(csvPath)) {
            // CSV Header
            writer.write("Timestamp,Energy,Error,Accuracy,ExecutionTime,NumParameters\n");
            
            // Data rows
            for (VQEResultHistory history : resultHistory) {
                writer.write(String.format("%s,%.8f,%.2e,%.2f,%.2f,%d\n",
                    history.getTimestamp(),
                    history.getEnergy(),
                    history.getError(),
                    history.getAccuracy(),
                    history.getExecutionTime() / 1000.0,
                    (int)history.getNumParameters()));
            }
            
            System.out.println("CSV export saved to: " + csvPath);
            
        } catch (IOException e) {
            System.err.println("Failed to export CSV: " + e.getMessage());
        }
    }
    
    /**
     * Internal class for tracking result history.
     */
    private static class VQEResultHistory {
        private final String timestamp;
        private final double energy;
        private final double error;
        private final double accuracy;
        private final long executionTime;
        private final int numParameters;
        
        public VQEResultHistory(VQEResults results, String hamiltonian, String circuitTemplate) {
            this.timestamp = LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME);
            this.energy = results.getOptimizedEnergy();
            this.error = results.getError();
            this.accuracy = results.getAccuracyPercent();
            this.executionTime = results.getExecutionTime();
            this.numParameters = results.getOptimizedParameters().length;
        }
        
        // Getters
        public String getTimestamp() { return timestamp; }
        public double getEnergy() { return energy; }
        public double getError() { return error; }
        public double getAccuracy() { return accuracy; }
        public long getExecutionTime() { return executionTime; }
        public int getNumParameters() { return numParameters; }
    }
    
    /**
     * Gets the number of iterations saved.
     */
    public int getIterationCount() {
        return iterationHistory.size();
    }
    
    /**
     * Gets the latest iteration data.
     */
    public IterationData getLatestIteration() {
        if (iterationHistory.isEmpty()) {
            return null;
        }
        return iterationHistory.get(iterationHistory.size() - 1);
    }
    
    /**
     * Clears iteration history.
     */
    public void clearIterationHistory() {
        iterationHistory.clear();
    }
    
    /**
     * Checks if iterative mode is enabled.
     */
    public boolean isIterativeMode() {
        return iterativeMode;
    }
}