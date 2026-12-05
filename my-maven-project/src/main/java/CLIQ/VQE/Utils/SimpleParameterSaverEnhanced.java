package CLIQ.VQE.Utils;

import CLIQ.VQE.Core.VQEExecutorEnhanced.VQEExecutionResults;
import CLIQ.VQE.Core.VQEExecutorEnhanced.VQEIterationResult;

import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;

/**
 * Simple enhanced parameter saver without external dependencies.
 * Uses basic JSON format for iteration tracking and saves both JSON and debug files.
 */
public class SimpleParameterSaverEnhanced {
    
    private final String outputPath;
    
    public SimpleParameterSaverEnhanced(String outputPath) {
        this.outputPath = outputPath;
    }
    
    /**
     * Saves enhanced VQE results with iteration history using simple JSON.
     * 
     * @param results Enhanced VQE execution results
     * @param hamiltonian Hamiltonian string
     * @param circuitTemplate Original circuit template
     */
    public void saveEnhancedResults(VQEExecutionResults results, String hamiltonian, String circuitTemplate) {
        // Save main results as JSON
        saveMainResultsAsJSON(results, hamiltonian, circuitTemplate);
        
        // Save iteration history as text file for debugging
        saveIterationHistoryAsText(results);
        
        System.out.println("Enhanced results saved to: " + outputPath);
    }
    
    /**
     * Saves main results as JSON.
     */
    private void saveMainResultsAsJSON(VQEExecutionResults results, String hamiltonian, String circuitTemplate) {
        String jsonFilename = outputPath;
        String debugFilename = outputPath.replace(".json", "_debug.txt");
        
        try (FileWriter writer = new FileWriter(jsonFilename)) {
            writer.write("{\n");
            writer.write("  \"metadata\": {\n");
            writer.write("    \"timestamp\": \"" + new SimpleDateFormat("yyyy-MM-dd HH:mm:ss").format(new Date()) + "\",\n");
            writer.write("    \"hamiltonian\": \"" + escapeJson(hamiltonian) + "\",\n");
            writer.write("    \"circuitTemplate\": \"" + escapeJson(circuitTemplate) + "\"\n");
            writer.write("  },\n");
            
            writer.write("  \"results\": {\n");
            writer.write("    \"optimizedEnergy\": " + results.getOptimizedEnergy() + ",\n");
            writer.write("    \"analyticalEnergy\": " + results.getAnalyticalEnergy() + ",\n");
            writer.write("    \"error\": " + results.getError() + ",\n");
            writer.write("    \"relativeError\": " + (results.getError() / Math.abs(results.getAnalyticalEnergy())) + ",\n");
            writer.write("    \"accuracyPercent\": " + results.getAccuracyPercent() + ",\n");
            writer.write("    \"numIterations\": " + results.getNumIterations() + ",\n");
            writer.write("    \"converged\": " + results.isConverged() + ",\n");
            writer.write("    \"executionTime\": " + results.getExecutionTime() + ",\n");
            writer.write("    \"finalCircuit\": \"" + escapeJson(results.getFinalCircuit()) + "\"\n");
            writer.write("  },\n");
            
            // Iteration summary
            List<VQEIterationResult> iterationResults = results.getIterationResults();
            if (!iterationResults.isEmpty()) {
                writer.write("  \"iterationsSummary\": {\n");
                writer.write("    \"totalIterations\": " + iterationResults.size() + ",\n");
                writer.write("    \"convergedIteration\": " + findConvergenceIteration(iterationResults) + ",\n");
                writer.write("    \"initialEnergy\": " + iterationResults.get(0).getEnergy() + ",\n");
                writer.write("    \"finalEnergy\": " + iterationResults.get(iterationResults.size() - 1).getEnergy() + ",\n");
                writer.write("    \"totalImprovement\": " + (iterationResults.get(0).getEnergy() - iterationResults.get(iterationResults.size() - 1).getEnergy()) + "\n");
                writer.write("  }\n");
            }
            
            writer.write("}\n");
            writer.close();
            
        } catch (IOException e) {
            System.err.println("Failed to save JSON results: " + e.getMessage());
        }
    }
    
    /**
     * Saves iteration history as human-readable text.
     */
    private void saveIterationHistoryAsText(VQEExecutionResults results) {
        String debugFilename = outputPath.replace(".json", "_iterations.txt");
        
        try (FileWriter writer = new FileWriter(debugFilename)) {
            writer.write("=== VQE Iteration History ===\\n\\n");
            
            List<VQEIterationResult> iterationResults = results.getIterationResults();
            for (int i = 0; i < iterationResults.size(); i++) {
                VQEIterationResult iteration = iterationResults.get(i);
                
                writer.write("Iteration " + (i + 1) + ":\\n");
                writer.write("  Energy: " + String.format("%.8f", iteration.getEnergy()) + "\\n");
                writer.write("  Converged: " + iteration.isConverged() + "\\n");
                writer.write("  Trust Radius: " + String.format("%.6f", iteration.getTrustRadius()) + "\\n");
                writer.write("  Parameters: [" + formatParameters(iteration.getParameters()) + "]\\n");
                
                // Term expectations
                if (iteration.getTermExpectations() != null && !iteration.getTermExpectations().isEmpty()) {
                    writer.write("  Expectations:\\n");
                    for (String term : iteration.getTermExpectations().keySet()) {
                        writer.write("    " + term + ": " + String.format("%.6f", iteration.getTermExpectations().get(term)) + "\\n");
                    }
                    writer.write("  Total: " + String.format("%.8f", iteration.getTotalExpectation()) + "\\n");
                }
                
                writer.write("\\n");
            }
            
            writer.close();
            
            System.out.println("Iteration history saved to: " + debugFilename);
            
        } catch (IOException e) {
            System.err.println("Failed to save iteration history: " + e.getMessage());
        }
    }
    
    /**
     * Finds the iteration where convergence was achieved.
     */
    private int findConvergenceIteration(List<VQEIterationResult> iterationResults) {
        for (int i = 0; i < iterationResults.size(); i++) {
            if (iterationResults.get(i).isConverged()) {
                return i + 1; // Return 1-based iteration number
            }
        }
        return -1; // Not converged
    }
    
    /**
     * Formats parameter array for display.
     */
    private String formatParameters(double[] parameters) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < parameters.length; i++) {
            if (i > 0) sb.append(", ");
            sb.append(String.format("%.4f", parameters[i]));
        }
        return sb.toString();
    }
    
    /**
     * Escapes JSON special characters.
     */
    private String escapeJson(String str) {
        return str.replace("\\", "\\\\")
                  .replace("\"", "\\\"")
                  .replace("\n", "\\n")
                  .replace("\r", "\\r")
                  .replace("\t", "\\t");
    }
}