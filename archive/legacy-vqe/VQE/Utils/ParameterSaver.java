package CLIQ.VQE.Utils;

import CLIQ.VQE.Core.VQEExecutor;

import java.io.FileWriter;
import java.io.IOException;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.List;

/**
 * Simplified parameter saving system for VQE results.
 * Supports basic JSON output and result tracking.
 */
public class ParameterSaver {
    
    private final String outputPath;
    private final List<String> resultHistory;
    private int iterationCount = 0;
    
    /**
     * Creates a new parameter saver with specified output path.
     */
    public ParameterSaver(String outputPath) {
        this.outputPath = outputPath;
        this.resultHistory = new ArrayList<>();
    }
    
    /**
     * Saves VQE results to JSON file.
     */
    public void saveResults(VQEExecutor.VQEResults results, String hamiltonian, String circuitTemplate) {
        try {
            String jsonContent = createBasicJSON(results, hamiltonian, circuitTemplate);
            
            try (FileWriter writer = new FileWriter(outputPath)) {
                writer.write(jsonContent);
            }
            
            System.out.println("Results saved to: " + outputPath);
            
        } catch (IOException e) {
            System.err.println("Failed to save results: " + e.getMessage());
        }
    }
    
    /**
     * Creates basic JSON content for results.
     */
    private String createBasicJSON(VQEExecutor.VQEResults results, String hamiltonian, String circuitTemplate) {
        StringBuilder json = new StringBuilder();
        String timestamp = LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME);
        
        json.append("{\n");
        json.append("  \"timestamp\": \"").append(timestamp).append("\",\n");
        json.append("  \"vqe_results\": {\n");
        json.append("    \"optimized_energy\": ").append(results.getOptimizedEnergy()).append(",\n");
        json.append("    \"analytical_energy\": ").append(results.getAnalyticalEnergy()).append(",\n");
        json.append("    \"absolute_error\": ").append(results.getError()).append(",\n");
        json.append("    \"relative_error_percent\": ").append(results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100).append(",\n");
        json.append("    \"execution_time_ms\": ").append(results.getExecutionTime()).append(",\n");
        json.append("    \"num_parameters\": ").append(results.getOptimizedParameters().length).append(",\n");
        
        // Parameters array
        json.append("    \"optimized_parameters\": [");
        double[] params = results.getOptimizedParameters();
        for (int i = 0; i < params.length; i++) {
            if (i > 0) json.append(", ");
            json.append(params[i]);
        }
        json.append("],\n");
        
        // Problem description
        json.append("    \"hamiltonian\": \"").append(escapeJsonString(hamiltonian)).append("\",\n");
        json.append("    \"circuit_template\": \"").append(escapeJsonString(circuitTemplate)).append("\",\n");
        json.append("    \"final_circuit\": \"").append(escapeJsonString(results.getFinalCircuit())).append("\",\n");
        
        // Performance metrics
        json.append("    \"accuracy_percent\": ").append(results.getAccuracyPercent()).append("\n");
        
        json.append("  }\n");
        json.append("}\n");
        
        return json.toString();
    }
    
    /**
     * Escapes special characters in JSON strings.
     */
    private String escapeJsonString(String str) {
        if (str == null) return "";
        return str.replace("\\", "\\\\")
                 .replace("\"", "\\\"")
                 .replace("\n", "\\n")
                 .replace("\r", "\\r")
                 .replace("\t", "\\t");
    }
    
    /**
     * Exports results to CSV format for analysis.
     */
    public void exportToCSV(String csvPath) {
        try {
            StringBuilder csv = new StringBuilder();
            
        // Header with iteration tracking
        csv.append("Iteration,Timestamp,OptimizedEnergy,AnalyticalEnergy,AbsoluteError,RelativeErrorPercent,");
        csv.append("ExecutionTime,NumParameters,AccuracyPercent\n");
            
            // Data row
            VQEExecutor.VQEResults results = resultHistory.isEmpty() ? null : 
                parseResultFromHistory(resultHistory.get(resultHistory.size() - 1));
            
            if (results != null) {
                String timestamp = LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME);
                csv.append(iterationCount).append(",");
                csv.append(timestamp).append(",");
                csv.append(results.getOptimizedEnergy()).append(",");
                csv.append(results.getAnalyticalEnergy()).append(",");
                csv.append(results.getError()).append(",");
                csv.append(results.getError() / Math.abs(results.getAnalyticalEnergy()) * 100).append(",");
                csv.append(results.getExecutionTime()).append(",");
                csv.append(results.getOptimizedParameters().length).append(",");
                csv.append(results.getAccuracyPercent()).append("\n");
                iterationCount++;
            }
            
            try (FileWriter writer = new FileWriter(csvPath)) {
                writer.write(csv.toString());
            }
            
            System.out.println("CSV exported to: " + csvPath);
            
        } catch (IOException e) {
            System.err.println("Failed to export CSV: " + e.getMessage());
        }
    }
    
    /**
     * Parses results from history string (simplified).
     */
    private VQEExecutor.VQEResults parseResultFromHistory(String historyEntry) {
        // This is a placeholder - in practice would parse from stored data
        return null;
    }
    
    /**
     * Adds result to history.
     */
    public void addToHistory(VQEExecutor.VQEResults results) {
        String entry = createBasicJSON(results, "", "");
        resultHistory.add(entry);
    }
    
    /**
     * Gets result history size.
     */
    public int getHistorySize() {
        return resultHistory.size();
    }
    
    /**
     * Clears result history.
     */
    public void clearHistory() {
        resultHistory.clear();
    }
}