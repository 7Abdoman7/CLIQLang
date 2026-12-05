package CLIQ.VQE.Utils;

import CLIQ.VQE.Core.VQEExecutorEnhanced.VQEExecutionResults;
import CLIQ.VQE.Core.VQEExecutorEnhanced.VQEIterationResult;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;

import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;

/**
 * Enhanced parameter saver with iteration-by-iteration data tracking.
 * Saves detailed VQE execution data including iteration history.
 */
public class ParameterSaverEnhanced {
    
    private final String outputPath;
    private final Gson gson;
    
    public ParameterSaverEnhanced(String outputPath) {
        this.outputPath = outputPath;
        this.gson = new GsonBuilder()
            .setPrettyPrinting()
            .setDateFormat("yyyy-MM-dd HH:mm:ss")
            .create();
    }
    
    /**
     * Saves enhanced VQE results with iteration history.
     * 
     * @param results Enhanced VQE execution results
     * @param hamiltonian Hamiltonian string
     * @param circuitTemplate Original circuit template
     */
    public void saveEnhancedResults(VQEExecutionResults results, String hamiltonian, String circuitTemplate) {
        try {
            JsonObject root = new JsonObject();
            
            // Metadata
            JsonObject metadata = new JsonObject();
            metadata.addProperty("timestamp", new SimpleDateFormat("yyyy-MM-dd HH:mm:ss").format(new Date()));
            metadata.addProperty("hamiltonian", hamiltonian);
            metadata.addProperty("circuitTemplate", circuitTemplate);
            
            // Final results
            JsonObject vqeResults = new JsonObject();
            vqeResults.addProperty("optimizedEnergy", results.getOptimizedEnergy());
            vqeResults.addProperty("analyticalEnergy", results.getAnalyticalEnergy());
            vqeResults.addProperty("error", results.getError());
            vqeResults.addProperty("relativeError", results.getError() / Math.abs(results.getAnalyticalEnergy()));
            vqeResults.addProperty("accuracyPercent", results.getAccuracyPercent());
            vqeResults.addProperty("numIterations", results.getNumIterations());
            vqeResults.addProperty("converged", results.isConverged());
            vqeResults.addProperty("executionTime", results.getExecutionTime());
            vqeResults.addProperty("finalCircuit", results.getFinalCircuit());
            
            root.add("metadata", metadata);
            root.add("results", vqeResults);
            
            // Iteration history
            JsonArray iterationsArray = new JsonArray();
            List<VQEIterationResult> iterationResults = results.getIterationResults();
            
            for (VQEIterationResult iteration : iterationResults) {
                JsonObject iterationObj = new JsonObject();
                iterationObj.addProperty("iteration", iteration.getIteration());
                iterationObj.addProperty("energy", iteration.getEnergy());
                iterationObj.addProperty("trustRadius", iteration.getTrustRadius());
                iterationObj.addProperty("converged", iteration.isConverged());
                iterationObj.addProperty("executionTime", iteration.getExecutionTime());
                
                // Parameters array
                JsonArray paramArray = new JsonArray();
                for (double param : iteration.getParameters()) {
                    paramArray.add(param);
                }
                iterationObj.add("parameters", paramArray);
                
                // Term expectations
                JsonObject expectations = new JsonObject();
                expectations.addProperty("total", iteration.getTotalExpectation());
                
                JsonObject termExpectations = new JsonObject();
                for (String term : iteration.getTermExpectations().keySet()) {
                    termExpectations.addProperty(term, iteration.getTermExpectations().get(term));
                }
                expectations.add("termBreakdown", termExpectations);
                iterationObj.add("expectations", expectations);
                
                iterationsArray.add(iterationObj);
            }
            
            root.add("iterations", iterationsArray);
            
            // Energy statistics
            if (!iterationResults.isEmpty()) {
                addEnergyStatistics(root, iterationResults);
            }
            
            // Parameter statistics
            addParameterStatistics(root, iterationResults);
            
            // Convergence analysis
            addConvergenceAnalysis(root, results, iterationResults);
            
            // Performance metrics
            addPerformanceMetrics(root, results);
            
            // Write to file
            File file = new File(outputPath);
            FileWriter writer = new FileWriter(file);
            writer.write(gson.toJson(root));
            writer.close();
            
            System.out.println("Enhanced results saved to: " + outputPath);
            
        } catch (IOException e) {
            System.err.println("Failed to save enhanced results: " + e.getMessage());
        }
    }
    
    /**
     * Adds energy statistics to results.
     */
    private void addEnergyStatistics(JsonObject root, List<VQEIterationResult> iterationResults) {
        JsonObject energyStats = new JsonObject();
        
        if (!iterationResults.isEmpty()) {
            double initialEnergy = iterationResults.get(0).getEnergy();
            double finalEnergy = iterationResults.get(iterationResults.size() - 1).getEnergy();
            double totalImprovement = initialEnergy - finalEnergy;
            
            energyStats.addProperty("initialEnergy", initialEnergy);
            energyStats.addProperty("finalEnergy", finalEnergy);
            energyStats.addProperty("totalImprovement", totalImprovement);
            energyStats.addProperty("averageImprovement", totalImprovement / (iterationResults.size() - 1));
            
            // Energy progression
            JsonArray energyArray = new JsonArray();
            for (VQEIterationResult iteration : iterationResults) {
                energyArray.add(iteration.getEnergy());
            }
            energyStats.add("energyProgression", energyArray);
        }
        
        root.add("energyStatistics", energyStats);
    }
    
    /**
     * Adds parameter statistics to results.
     */
    private void addParameterStatistics(JsonObject root, List<VQEIterationResult> iterationResults) {
        JsonObject paramStats = new JsonObject();
        
        if (!iterationResults.isEmpty()) {
            // Parameter change statistics
            List<Double> paramChanges = new ArrayList<>();
            for (int i = 1; i < iterationResults.size(); i++) {
                double[] currentParams = iterationResults.get(i).getParameters();
                double[] previousParams = iterationResults.get(i - 1).getParameters();
                
                double maxChange = 0.0;
                for (int j = 0; j < currentParams.length; j++) {
                    double change = Math.abs(currentParams[j] - previousParams[j]);
                    maxChange = Math.max(maxChange, change);
                }
                paramChanges.add(maxChange);
            }
            
            // Calculate statistics
            double avgParamChange = paramChanges.stream().mapToDouble(Double::doubleValue).average().orElse(0.0);
            double maxParamChange = paramChanges.stream().mapToDouble(Double::doubleValue).max().orElse(0.0);
            
                // Final parameter distribution
            if (!iterationResults.isEmpty()) {
                double[] finalParams = iterationResults.get(iterationResults.size() - 1).getParameters();
                JsonArray finalParamArray = new JsonArray();
                for (double param : finalParams) {
                    finalParamArray.add(param);
                }
                
                paramStats.addProperty("parameterCount", finalParams.length);
                paramStats.add("finalParameters", finalParamArray);
                paramStats.addProperty("averageParameterChange", avgParamChange);
                paramStats.addProperty("maximumParameterChange", maxParamChange);
                
                // Parameter change history (last 10 iterations)
                int historySize = Math.max(0, paramChanges.size() - 10);
                int startIndex = Math.max(0, paramChanges.size() - historySize);
                List<Double> recentChanges = paramChanges.subList(startIndex, paramChanges.size());
                
                JsonArray changeHistoryArray = new JsonArray();
                for (Double change : recentChanges) {
                    changeHistoryArray.add(change);
                }
                paramStats.add("parameterChangeHistory", changeHistoryArray);
            }
        }
        
        root.add("parameterStatistics", paramStats);
    }
    
    /**
     * Adds convergence analysis to results.
     */
    private void addConvergenceAnalysis(JsonObject root, VQEExecutionResults results, List<VQEIterationResult> iterationResults) {
        JsonObject convergence = new JsonObject();
        
        if (!iterationResults.isEmpty()) {
            // Find convergence point
            int convergenceIteration = -1;
            for (int i = 0; i < iterationResults.size(); i++) {
                if (iterationResults.get(i).isConverged()) {
                    convergenceIteration = i;
                    break;
                }
            }
            
            convergence.addProperty("achieved", results.isConverged());
            convergence.addProperty("convergenceIteration", convergenceIteration);
            convergence.addProperty("convergenceRate", (double) convergenceIteration / iterationResults.size() * 100);
            
            // Convergence criteria analysis
            if (convergenceIteration >= 0) {
                VQEIterationResult convergenceIter = iterationResults.get(convergenceIteration);
                convergence.addProperty("finalEnergy", convergenceIter.getEnergy());
                convergence.addProperty("finalTrustRadius", convergenceIter.getTrustRadius());
                convergence.addProperty("energyStagnation", convergenceIter.getExecutionTime() > 100); // Simple heuristic
            }
        }
        
        root.add("convergenceAnalysis", convergence);
    }
    
    /**
     * Adds performance metrics to results.
     */
    private void addPerformanceMetrics(JsonObject root, VQEExecutionResults results) {
        JsonObject performance = new JsonObject();
        
        // Timing metrics
        double avgIterationTime = (double) results.getExecutionTime() / results.getNumIterations();
        double iterationsPerSecond = 1000.0 / avgIterationTime;
        
        performance.addProperty("totalExecutionTime", results.getExecutionTime());
        performance.addProperty("averageIterationTime", avgIterationTime);
        performance.addProperty("iterationsPerSecond", iterationsPerSecond);
        performance.addProperty("parameterUpdatesPerSecond", 
            (double) results.getIterationResults().size() / (results.getExecutionTime() / 1000.0));
        
        // Efficiency metrics
        double convergenceEfficiency = results.isConverged() ? 
            (double) (results.getNumIterations() - 1) / results.getNumIterations() : 0.0;
        
        performance.addProperty("convergenceEfficiency", convergenceEfficiency);
        performance.addProperty("optimizationEfficiency", 
            results.isConverged() ? "optimal" : "incomplete");
        
        root.add("performanceMetrics", performance);
    }
}