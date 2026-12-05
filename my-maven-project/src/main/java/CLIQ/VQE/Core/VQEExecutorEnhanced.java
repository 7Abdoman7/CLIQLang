package CLIQ.VQE.Core;

import CLIQ.VQE.Hamiltonian.Hamiltonian;
import CLIQ.VQE.Hamiltonian.HamiltonianParser;
import CLIQ.VQE.Hamiltonian.QubitCalculator;
import CLIQ.VQE.Optimization.COBYLAOptimizer;
import CLIQ.VQE.Calculation.ExpectationValueCalculator;
import CLIQ.VQE.Analysis.AnalyticalSolver;
import CLIQ.VQE.Utils.VQEConstants;
// // import CLIQ.VQE.Utils.ProgressReporter; // ProgressReporter not available // ProgressReporter not available
import CLIQ.VQE.Utils.ParameterSaverEnhanced;
import CLIQ.VQE.Debugging.VQEDebugLogger;

import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Enhanced VQE executor with debugging capabilities and detailed iteration tracking.
 * Provides comprehensive logging of optimization progress and per-iteration analysis.
 */
public class VQEExecutorEnhanced {
    
    private final Hamiltonian hamiltonian;
    private final String circuitTemplate;
    private final COBYLAOptimizer optimizer;
    private final ExpectationValueCalculator expectationCalculator;
    private final AnalyticalSolver analyticalSolver;
    // private final ProgressReporter progressReporter; // ProgressReporter not available
    private boolean enableGPU;
    private int numShots;
    private final boolean saveParameters;
    private final String outputPath;
    private final boolean debugMode;
    private final int fixedIterations;
    private final int fixedShots;
    
    // Enhanced debugging data
    private VQEDebugLogger debugLogger;
    private List<VQEIterationResult> iterationResults;
    
    // Results storage
    private double[] optimizedParameters;
    private double optimizedEnergy;
    private double analyticalEnergy;
    private double error;
    private int numIterations;
    private long executionTime;
    private boolean converged;
    
    /**
     * Configuration for enhanced VQE execution.
     */
    public static class VQEConfiguration {
        private boolean enableGPU = false;
        private boolean saveParameters = true;
        private String outputPath = "./vqe_results.json";
        private boolean debugMode = false;
        private int fixedIterations = -1; // -1 = use optimizer default
        private int fixedShots = -1; // -1 = use optimizer default
        private double tolerance = -1; // -1 = use default
        private int maxIterations = -1; // -1 = use default
        private double initialStepSize = -1; // -1 = use default
        
        // Getters and setters
        public boolean isEnableGPU() { return enableGPU; }
        public VQEConfiguration setEnableGPU(boolean enableGPU) { this.enableGPU = enableGPU; return this; }
        public boolean isSaveParameters() { return saveParameters; }
        public VQEConfiguration setSaveParameters(boolean saveParameters) { this.saveParameters = saveParameters; return this; }
        public String getOutputPath() { return outputPath; }
        public VQEConfiguration setOutputPath(String outputPath) { this.outputPath = outputPath; return this; }
        public boolean isDebugMode() { return debugMode; }
        public VQEConfiguration setDebugMode(boolean debugMode) { this.debugMode = debugMode; return this; }
        public int getFixedIterations() { return fixedIterations; }
        public VQEConfiguration setFixedIterations(int fixedIterations) { this.fixedIterations = fixedIterations; return this; }
        public int getFixedShots() { return fixedShots; }
        public VQEConfiguration setFixedShots(int fixedShots) { this.fixedShots = fixedShots; return this; }
        public double getTolerance() { return tolerance; }
        public VQEConfiguration setTolerance(double tolerance) { this.tolerance = tolerance; return this; }
        public int getMaxIterations() { return maxIterations; }
        public VQEConfiguration setMaxIterations(int maxIterations) { this.maxIterations = maxIterations; return this; }
        public double getInitialStepSize() { return initialStepSize; }
        public VQEConfiguration setInitialStepSize(double initialStepSize) { this.initialStepSize = initialStepSize; return this; }
        
        /**
         * Validate configuration parameters.
         */
        public List<String> validate() {
            List<String> errors = new ArrayList<>();
            
            if (fixedIterations < 0 && fixedIterations != -1) {
                errors.add("Fixed iterations must be non-negative");
            }
            if (fixedShots < 0 && fixedShots != -1) {
                errors.add("Fixed shots must be non-negative");
            }
            if (tolerance > 0 && tolerance != -1) {
                errors.add("Tolerance must be non-positive (<= 0)");
            }
            if (maxIterations < 0 && maxIterations != -1) {
                errors.add("Max iterations must be non-negative");
            }
            if (initialStepSize < 0 && initialStepSize != -1) {
                errors.add("Initial step size must be positive");
            }
            
            return errors;
        }
    }
    
    /**
     * Result of a single VQE iteration.
     */
    public static class VQEIterationResult {
        private final int iteration;
        private final double[] parameters;
        private final double energy;
        private final Map<String, Double> termExpectations;
        private final double totalExpectation;
        private final double trustRadius;
        private final boolean converged;
        private final long executionTime;
        
        public VQEIterationResult(int iteration, double[] parameters, double energy, 
                Map<String, Double> termExpectations, double totalExpectation, 
                double trustRadius, boolean converged, long executionTime) {
            this.iteration = iteration;
            this.parameters = parameters.clone();
            this.energy = energy;
            this.termExpectations = new HashMap<>(termExpectations);
            this.totalExpectation = totalExpectation;
            this.trustRadius = trustRadius;
            this.converged = converged;
            this.executionTime = executionTime;
        }
        
        // Getters
        public int getIteration() { return iteration; }
        public double[] getParameters() { return parameters.clone(); }
        public double getEnergy() { return energy; }
        public Map<String, Double> getTermExpectations() { return new HashMap<>(termExpectations); }
        public double getTotalExpectation() { return totalExpectation; }
        public double getTrustRadius() { return trustRadius; }
        public boolean isConverged() { return converged; }
        public long getExecutionTime() { return executionTime; }
    }
    
    /**
     * Creates a new enhanced VQE executor with default configuration.
     */
    public VQEExecutorEnhanced(String hamiltonianString, String circuitTemplate) {
        this(hamiltonianString, circuitTemplate, new VQEConfiguration());
    }
    
    /**
     * Creates a new enhanced VQE executor with custom configuration.
     */
    public VQEExecutorEnhanced(String hamiltonianString, String circuitTemplate, VQEConfiguration config) {
        // Validate configuration
        List<String> errors = config.validate();
        if (!errors.isEmpty()) {
            throw new IllegalArgumentException("Invalid VQE configuration:\n" + String.join("\n", errors));
        }
        
// Parse Hamiltonian
int numQubits = QubitCalculator.calculateQubits(hamiltonianString);
this.hamiltonian = Hamiltonian.fromString(hamiltonianString);
        
        // Store configuration
        this.circuitTemplate = circuitTemplate;
        this.saveParameters = config.isSaveParameters();
        this.outputPath = config.getOutputPath();
        this.debugMode = config.isDebugMode();
        this.fixedIterations = config.getFixedIterations();
        this.fixedShots = config.getFixedShots();
        this.enableGPU = config.isEnableGPU();
        
        // Hardware configuration (GPU optimization not available)
        
// Apply fixed values
if (fixedShots > 0) {
    this.numShots = fixedShots;
} else {
    this.numShots = VQEConstants.DEFAULT_NUM_SHOTS;
}

// Get initial step size
double initialStepSize = config.getInitialStepSize();
if (initialStepSize <= 0) {
    initialStepSize = VQEConstants.COByla_INITIAL_STEP_SIZE;
}
        
        // Hardware configuration (GPU optimization not available)
        
        // Initialize components with configuration
        this.optimizer = createCOBYLAOptimizer(config);
        this.expectationCalculator = new ExpectationValueCalculator(hamiltonian, 
            this.numShots, VQEConstants.ENABLE_NOISE_MITIGATION);
        this.analyticalSolver = new AnalyticalSolver();
        // this.progressReporter = new ProgressReporter(); // ProgressReporter not available
        
        // Initialize debug logger
        this.debugLogger = new VQEDebugLogger(debugMode, outputPath);
        this.iterationResults = new ArrayList<>();
        
        // Print hardware optimization recommendations
        // GPU optimization recommendations not available
        
        System.out.println("\\n=== Enhanced VQE Executor Initialized ===");
        System.out.println("  Hamiltonian: " + hamiltonianString);
        System.out.println("  Circuit: " + circuitTemplate);
        System.out.println("  Number of qubits: " + hamiltonian.getNumQubits());
        System.out.println("  Number of terms: " + hamiltonian.getOperators().size());
        System.out.println("  GPU acceleration: " + this.enableGPU);
        System.out.println("  Debug mode: " + this.debugMode);
        System.out.println("  Fixed iterations: " + (fixedIterations > 0 ? fixedIterations : "auto"));
        System.out.println("  Fixed shots: " + (fixedShots > 0 ? fixedShots : "auto"));
        System.out.println("  Tolerance: " + (config.getTolerance() > 0 ? config.getTolerance() : "auto"));
        System.out.println("  Max iterations: " + (config.getMaxIterations() > 0 ? config.getMaxIterations() : "auto"));
        System.out.println("  Initial step size: " + (config.getInitialStepSize() > 0 ? config.getInitialStepSize() : "auto"));
    }
    
    /**
     * Creates COBYLA optimizer with custom parameters.
     */
    private COBYLAOptimizer createCOBYLAOptimizer(VQEConfiguration config) {
        if (config.getTolerance() > 0 && config.getMaxIterations() > 0 && config.getInitialStepSize() > 0) {
            return new COBYLAOptimizer(config.getTolerance(), config.getMaxIterations(), config.getInitialStepSize());
        } else {
            return new COBYLAOptimizer(); // Use defaults
        }
    }
    
    /**
     * Executes the complete enhanced VQE workflow with detailed debugging.
     */
    public VQEExecutionResults execute() {
        long startTime = System.currentTimeMillis();
        
        System.out.println("\\n=== Starting Enhanced VQE Execution ===");
        
        if (debugMode) {
            debugLogger.logDebugConfiguration(hamiltonian, circuitTemplate, optimizer, expectationCalculator);
        }
        
        try {
            // Step 1: Extract and initialize parameters
            ParameterManager parameterManager = new ParameterManager(circuitTemplate);
            double[] initialParameters = parameterManager.getInitialParameters();
            
            if (debugMode) {
                debugLogger.logParameterInitialization(initialParameters);
            }
            
// Step 2: Calculate analytical solution for validation
AnalyticalSolver.AnalyticalResult analyticalResult = AnalyticalSolver.solveHamiltonian(hamiltonian);
if (analyticalResult != null) {
    analyticalEnergy = analyticalResult.getGroundStateEnergy();
} else {
    analyticalEnergy = Double.NaN;
}
            
            if (debugMode) {
                debugLogger.logAnalyticalSolution(analyticalEnergy);
            }
            
// Step 3: Enhanced VQE optimization with iteration tracking
VQEObjectiveFunction objectiveFunction = 
    new VQEObjectiveFunction(parameterManager, expectationCalculator, debugLogger);
    
// Store initial state
double initialEnergy = objectiveFunction.evaluate(initialParameters);
VQEIterationResult initialResult = new VQEIterationResult(0, initialParameters, 
    initialEnergy, 
    objectiveFunction.getLastTermExpectations(), objectiveFunction.getLastTotalExpectation(),
    0.0, false, 0);
iterationResults.add(initialResult);
            
            if (debugMode) {
                debugLogger.logIterationStart(0, initialParameters);
            }
            
            // Run optimization with detailed iteration tracking
            double[] currentParameters = initialParameters.clone();
            double currentEnergy = Double.MAX_VALUE;
            double bestEnergy = Double.MAX_VALUE;
            double[] bestParameters = initialParameters.clone();
            boolean hasConverged = false;
            int stagnationCount = 0;
            
            int maxIterations = fixedIterations > 0 ? fixedIterations : VQEConstants.COByla_MAX_ITERATIONS;
            
            System.out.println("\\n=== Starting Enhanced Optimization ===");
            System.out.println("Max iterations: " + maxIterations);
            
            for (int iteration = 1; iteration <= maxIterations; iteration++) {
                long iterStartTime = System.currentTimeMillis();
                
                // Store parameters before optimization step
                double[] parametersBefore = currentParameters.clone();
                
// Run one COBYLA optimization step (using full optimization with callback)
double[] optimizedStep = optimizer.optimize(currentParameters, objectiveFunction, new COBYLAOptimizer.IterationCallback() {
    @Override
    public void onIteration(int iter, double energy, double[] params, double trustRadius, double execTime) {
        // Store iteration result
        VQEIterationResult iterResult = new VQEIterationResult(iter, params, energy,
            objectiveFunction.getLastTermExpectations(), objectiveFunction.getLastTotalExpectation(),
            trustRadius, false, (long)execTime);
        iterationResults.add(iterResult);
        
        // Log iteration details
        if (debugMode) {
            debugLogger.logIterationDetails(iterResult, 0, 0, energy, 0);
        }
        
        // Progress reporting
        // if (iter % 10 == 0 || iter == maxIterations || false) {
        //    progressReporter.reportEnhancedProgress(iter, maxIterations, energy, 
        //        energy, analyticalEnergy, params, 0, trustRadius);
        // }
    }
});
                
                // Update current state
                currentParameters = optimizedStep;
                currentEnergy = objectiveFunction.evaluate(optimizedStep);
                long iterExecutionTime = System.currentTimeMillis() - iterStartTime;
                
                // Check for convergence
                double energyImprovement = bestEnergy - currentEnergy;
                double paramChange = calculateParameterChange(currentParameters, parametersBefore);
                
                boolean convergedThisIteration = (Math.abs(energyImprovement) < VQEConstants.CONVERGENCE_ENERGY_TOLERANCE) &&
                                        (paramChange < VQEConstants.CONVERGENCE_PARAMETER_TOLERANCE);
                
                if (convergedThisIteration) {
                    hasConverged = true;
                    converged = true;
                }
                
                // Update best solution
                if (currentEnergy < bestEnergy) {
                    bestEnergy = currentEnergy;
                    bestParameters = currentParameters.clone();
                    stagnationCount = 0;
                } else {
                    stagnationCount++;
                }
                
                // Create iteration result
                VQEIterationResult iterResult = new VQEIterationResult(iteration, currentParameters, currentEnergy,
                    objectiveFunction.getLastTermExpectations(), objectiveFunction.getLastTotalExpectation(),
                    0.0, convergedThisIteration, iterExecutionTime);
                iterationResults.add(iterResult);
                
                // Log iteration details
                if (debugMode) {
                    debugLogger.logIterationDetails(iterResult, energyImprovement, paramChange, bestEnergy, 0);
                }
                
// Progress reporting
        if (iteration % 10 == 0 || iteration == maxIterations || convergedThisIteration) {
            // progressReporter.reportEnhancedProgress(iteration, maxIterations, currentEnergy, 
            //     bestEnergy, analyticalEnergy, currentParameters, paramChange, 0.0);
        }
                
                // Check convergence conditions
                if (convergedThisIteration) {
                    System.out.println("\\n✅ Convergence achieved at iteration " + iteration);
                    break;
                }
                
                if (iteration == maxIterations) {
                    System.out.println("\\n⏱️ Maximum iterations reached");
                    converged = false; // Ensure convergence flag reflects actual state
                    break;
                }
            }
            
            // Set final results
            this.optimizedParameters = bestParameters;
            this.optimizedEnergy = bestEnergy;
            this.numIterations = iterationResults.size();
            this.converged = converged;
            this.error = Math.abs(optimizedEnergy - analyticalEnergy);
            this.executionTime = System.currentTimeMillis() - startTime;
            
            // Generate final circuit with optimized parameters
            String finalCircuit = parameterManager.substituteParameters(optimizedParameters);
            
            // Save enhanced results
            if (saveParameters) {
                saveEnhancedResults(finalCircuit);
            }
            
            // Final debug summary
            if (debugMode) {
                debugLogger.logOptimizationSummary(this, finalCircuit);
            }
            
            return new VQEExecutionResults(optimizedParameters, optimizedEnergy, analyticalEnergy, 
                error, numIterations, executionTime, finalCircuit, converged, iterationResults);
                
        } catch (Exception e) {
            System.err.println("Enhanced VQE execution failed: " + e.getMessage());
            e.printStackTrace();
            return null;
        }
    }
    
    /**
     * Calculates maximum parameter change between iterations.
     */
    private double calculateParameterChange(double[] params1, double[] params2) {
        if (params1.length != params2.length) return Double.MAX_VALUE;
        
        double maxChange = 0.0;
        for (int i = 0; i < params1.length; i++) {
            double change = Math.abs(params1[i] - params2[i]);
            maxChange = Math.max(maxChange, change);
        }
        return maxChange;
    }
    
    /**
     * Saves enhanced results with iteration data.
     */
    private void saveEnhancedResults(String finalCircuit) {
        VQEExecutionResults results = new VQEExecutionResults(optimizedParameters, optimizedEnergy, analyticalEnergy,
            error, numIterations, executionTime, finalCircuit, converged, iterationResults);
        
        ParameterSaverEnhanced saver = new ParameterSaverEnhanced(outputPath);
        saver.saveEnhancedResults(results, hamiltonian.toString(), circuitTemplate);
        
        System.out.println("\\n💾 Results saved to: " + outputPath);
    }
    
    /**
     * Enhanced objective function with detailed debugging.
     */
    private class VQEObjectiveFunction implements COBYLAOptimizer.ObjectiveFunction {
        
        private final ParameterManager parameterManager;
        private final ExpectationValueCalculator expectationCalculator;
        private final VQEDebugLogger debugLogger;
        
        // Store last calculation details for logging
        private Map<String, Double> lastTermExpectations;
        private double lastTotalExpectation;
        
        public VQEObjectiveFunction(ParameterManager parameterManager, 
                               ExpectationValueCalculator expectationCalculator, VQEDebugLogger debugLogger) {
            this.parameterManager = parameterManager;
            this.expectationCalculator = expectationCalculator;
            this.debugLogger = debugLogger;
        }
        
        @Override
        public double evaluate(double[] parameters) {
            try {
                // Build circuit with current parameters
                String circuit = parameterManager.substituteParameters(parameters);
                
// Calculate expectation value with term breakdown
double totalExpectation = expectationCalculator.calculateExpectationValue(parameters, new ExpectationValueCalculator.CircuitBuilder() {
    @Override
    public String buildCircuit(double[] params) {
        return circuitTemplate;
    }
});
                
// Store for debugging
lastTermExpectations = new HashMap<>();
lastTotalExpectation = totalExpectation;
                
                return totalExpectation;
                
            } catch (Exception e) {
                debugLogger.logCalculationError(e);
                return Double.MAX_VALUE; // Return large value on error
            }
        }
        
        // Getters for debug access
        public Map<String, Double> getLastTermExpectations() { 
            return new HashMap<>(lastTermExpectations); 
        }
        
        public double getLastTotalExpectation() { 
            return lastTotalExpectation; 
        }
    }
    
    /**
     * Enhanced results container with iteration data.
     */
    public static class VQEExecutionResults {
        private final double[] optimizedParameters;
        private final double optimizedEnergy;
        private final double analyticalEnergy;
        private final double error;
        private final int numIterations;
        private final long executionTime;
        private final String finalCircuit;
        private final boolean converged;
        private final List<VQEIterationResult> iterationResults;
        
        public VQEExecutionResults(double[] optimizedParameters, double optimizedEnergy, 
                double analyticalEnergy, double error, int numIterations, long executionTime, 
                String finalCircuit, boolean converged, List<VQEIterationResult> iterationResults) {
            this.optimizedParameters = optimizedParameters;
            this.optimizedEnergy = optimizedEnergy;
            this.analyticalEnergy = analyticalEnergy;
            this.error = error;
            this.numIterations = numIterations;
            this.executionTime = executionTime;
            this.finalCircuit = finalCircuit;
            this.converged = converged;
            this.iterationResults = new ArrayList<>(iterationResults);
        }
        
        // Getters
        public double[] getOptimizedParameters() { return optimizedParameters; }
        public double getOptimizedEnergy() { return optimizedEnergy; }
        public double getAnalyticalEnergy() { return analyticalEnergy; }
        public double getError() { return error; }
        public int getNumIterations() { return numIterations; }
        public long getExecutionTime() { return executionTime; }
        public String getFinalCircuit() { return finalCircuit; }
        public boolean isConverged() { return converged; }
        public List<VQEIterationResult> getIterationResults() { return new ArrayList<>(iterationResults); }
        
        public double getAccuracyPercent() {
            return (1.0 - error / Math.abs(analyticalEnergy)) * 100;
        }
        
        public VQEIterationResult getLastIteration() {
            return iterationResults.isEmpty() ? null : iterationResults.get(iterationResults.size() - 1);
        }
    }
}