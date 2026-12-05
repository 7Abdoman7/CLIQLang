package CLIQ.VQE.Core;

import CLIQ.VQE.Hamiltonian.Hamiltonian;
import CLIQ.VQE.Hamiltonian.HamiltonianParser;
import CLIQ.VQE.Optimization.COBYLAOptimizer;
import CLIQ.VQE.Calculation.ExpectationValueCalculator;
import CLIQ.VQE.Analysis.AnalyticalSolver;
import CLIQ.VQE.Utils.VQEConstants;
import CLIQ.VQE.Utils.ProgressReporter;
import CLIQ.VQE.Utils.GPUOptimizer;
import CLIQ.VQE.Utils.ParameterSaver;

import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;

/**
 * Main VQE executor that orchestrates the complete VQE workflow.
 * Coordinates Hamiltonian parsing, parameter optimization, and result analysis.
 */
public class VQEExecutor {
    
    private final Hamiltonian hamiltonian;
    private final String circuitTemplate;
    private final COBYLAOptimizer optimizer;
    private final ExpectationValueCalculator expectationCalculator;
    private final AnalyticalSolver analyticalSolver;
    private final ProgressReporter progressReporter;
    private final boolean enableGPU;
    private final boolean saveParameters;
    private final String outputPath;
    
    // Results storage
    private double[] optimizedParameters;
    private double optimizedEnergy;
    private double analyticalEnergy;
    private double error;
    private int numIterations;
    private long executionTime;
    
    /**
     * Creates a new VQE executor.
     */
    public VQEExecutor(String hamiltonianString, String circuitTemplate) {
        this(hamiltonianString, circuitTemplate, false, true, "./vqe_results.json");
    }
    
    /**
     * Creates a new VQE executor with custom options.
     */
    public VQEExecutor(String hamiltonianString, String circuitTemplate, 
            boolean enableGPU, boolean saveParameters, String outputPath) {
        
        // Parse Hamiltonian
        HamiltonianParser parser = new HamiltonianParser();
        this.hamiltonian = parser.parse(hamiltonianString);
        
        this.circuitTemplate = circuitTemplate;
        this.saveParameters = saveParameters;
        this.outputPath = outputPath;
        
        // Optimize configuration for hardware
        GPUOptimizer.VQEConfiguration config = new GPUOptimizer.VQEConfiguration();
        config.setGpuEnabled(enableGPU);
        config.setGpuForced(enableGPU); // User explicitly requested GPU
        config.setNumShots(VQEConstants.DEFAULT_NUM_SHOTS);
        config.setTrustRadius(VQEConstants.COByla_INITIAL_STEP_SIZE);
        
        GPUOptimizer.VQEConfiguration optimizedConfig = GPUOptimizer.optimizeForHardware(config);
        this.enableGPU = optimizedConfig.isGpuEnabled();
        
        // Initialize components with optimized configuration
        this.optimizer = new COBYLAOptimizer();
        this.expectationCalculator = new ExpectationValueCalculator(hamiltonian, 
            optimizedConfig.getNumShots(), VQEConstants.ENABLE_NOISE_MITIGATION);
        this.analyticalSolver = new AnalyticalSolver(hamiltonian);
        this.progressReporter = new ProgressReporter();
        
        // Print hardware optimization recommendations
        GPUOptimizer.printOptimizationRecommendations();
        
        System.out.println("\nVQE Executor initialized:");
        System.out.println("  Hamiltonian: " + hamiltonianString);
        System.out.println("  Number of qubits: " + hamiltonian.getNumQubits());
        System.out.println("  Number of terms: " + hamiltonian.getTerms().size());
        System.out.println("  GPU acceleration: " + this.enableGPU + " (optimized from " + enableGPU + ")");
        System.out.println("  Parameter saving: " + saveParameters);
        System.out.println("  Optimized shots: " + optimizedConfig.getNumShots());
    }
    
    /**
     * Executes the complete VQE workflow.
     */
    public VQEResults execute() {
        long startTime = System.currentTimeMillis();
        
        System.out.println("\n=== Starting VQE Execution ===");
        
        try {
            // Step 1: Extract and initialize parameters
            ParameterManager parameterManager = new ParameterManager(circuitTemplate);
            double[] initialParameters = parameterManager.getInitialParameters();
            
            // Step 1: Parameter initialization (quiet mode)
            double[] initialParameters = parameterManager.getInitialParameters();
            
            // Step 2: Calculate analytical solution for validation
            analyticalEnergy = analyticalSolver.calculateGroundStateEnergy();
            
            // Step 3: VQE optimization (quiet mode)
            COBYLAOptimizer.ObjectiveFunction objectiveFunction = 
                new VQEObjectiveFunction(parameterManager, expectationCalculator);
            
            // Run optimization
            optimizedParameters = optimizer.optimize(initialParameters, objectiveFunction);
            optimizedEnergy = objectiveFunction.evaluate(optimizedParameters);
            
            // Calculate error and statistics
            error = Math.abs(optimizedEnergy - analyticalEnergy);
            executionTime = System.currentTimeMillis() - startTime;
            
            // Generate final circuit with optimized parameters
            String finalCircuit = parameterManager.substituteParameters(optimizedParameters);
            
            // Step 8: Save results if requested
            if (saveParameters) {
                saveResultsEnhanced(finalCircuit);
            }
            
            return new VQEResults(optimizedParameters, optimizedEnergy, analyticalEnergy, 
                error, numIterations, executionTime, finalCircuit);
                
        } catch (Exception e) {
            System.err.println("VQE execution failed: " + e.getMessage());
            e.printStackTrace();
            return null;
        }
    }
    
    /**
     * Reports final results (optimized for speed).
     */
    private void reportResults(String finalCircuit) {
        double accuracy = (1.0 - error / Math.abs(analyticalEnergy)) * 100;
        
        System.out.println("\n=== VQE Results ===");
        System.out.printf("Energy: %.6f (target: %.6f) | Error: %.2e | Accuracy: %.1f%% | Time: %dms\n", 
            optimizedEnergy, analyticalEnergy, error, accuracy, executionTime);
        System.out.println("Parameters: " + Arrays.toString(optimizedParameters));
        System.out.println("Final: " + finalCircuit);
    }
    
    /**
     * Saves results using enhanced parameter saver.
     */
    private void saveResultsEnhanced(String finalCircuit) {
        VQEResults results = new VQEResults(optimizedParameters, optimizedEnergy, analyticalEnergy, 
            error, numIterations, executionTime, finalCircuit);
        
        ParameterSaver saver = new ParameterSaver(outputPath);
        saver.saveResults(results, hamiltonian.toString(), circuitTemplate);
        
        // Also export to CSV for analysis
        String csvPath = outputPath.replace(".json", "_history.csv");
        saver.exportToCSV(csvPath);
    }
    
    /**
     * Legacy save method for backward compatibility.
     */
    private void saveResults(String finalCircuit) {
        saveResultsEnhanced(finalCircuit);
    }
    
    /**
     * Objective function for VQE optimization.
     */
    private class VQEObjectiveFunction implements COBYLAOptimizer.ObjectiveFunction {
        
        private final ParameterManager parameterManager;
        private final ExpectationValueCalculator expectationCalculator;
        
        public VQEObjectiveFunction(ParameterManager parameterManager, 
                ExpectationValueCalculator expectationCalculator) {
            this.parameterManager = parameterManager;
            this.expectationCalculator = expectationCalculator;
        }
        
        @Override
        public double evaluate(double[] parameters) {
            try {
                // Build circuit with current parameters
                String circuit = parameterManager.substituteParameters(parameters);
                
                // Calculate expectation value
                ExpectationValueCalculator.CircuitBuilder builder = 
                    new ExpectationValueCalculator.CircuitBuilder() {
                        @Override
                        public String buildCircuit(double[] params) {
                            return parameterManager.substituteParameters(params);
                        }
                    };
                
                return expectationCalculator.calculateExpectationValue(parameters, builder);
                
            } catch (Exception e) {
                System.err.println("Error in objective function: " + e.getMessage());
                return Double.MAX_VALUE; // Return large value on error
            }
        }
    }
    
    /**
     * Container for VQE results.
     */
    public static class VQEResults {
        private final double[] optimizedParameters;
        private final double optimizedEnergy;
        private final double analyticalEnergy;
        private final double error;
        private final int numIterations;
        private final long executionTime;
        private final String finalCircuit;
        
        public VQEResults(double[] optimizedParameters, double optimizedEnergy, 
                double analyticalEnergy, double error, int numIterations, 
                long executionTime, String finalCircuit) {
            this.optimizedParameters = optimizedParameters;
            this.optimizedEnergy = optimizedEnergy;
            this.analyticalEnergy = analyticalEnergy;
            this.error = error;
            this.numIterations = numIterations;
            this.executionTime = executionTime;
            this.finalCircuit = finalCircuit;
        }
        
        // Getters
        public double[] getOptimizedParameters() { return optimizedParameters; }
        public double getOptimizedEnergy() { return optimizedEnergy; }
        public double getAnalyticalEnergy() { return analyticalEnergy; }
        public double getError() { return error; }
        public int getNumIterations() { return numIterations; }
        public long getExecutionTime() { return executionTime; }
        public String getFinalCircuit() { return finalCircuit; }
        
        public double getAccuracyPercent() {
            return (1.0 - error / Math.abs(analyticalEnergy)) * 100;
        }
    }
}