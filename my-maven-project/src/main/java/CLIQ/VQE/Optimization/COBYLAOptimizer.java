package CLIQ.VQE.Optimization;

import CLIQ.VQE.Utils.VQEConstants;
import CLIQ.VQE.Optimization.ProgressReporter;

import java.util.ArrayList;
import java.util.List;
import java.util.Random;

/**
 * COBYLA optimization algorithm for VQE parameter optimization.
 * Implements the Constrained Optimization by Linear Approximation algorithm.
 */
public class COBYLAOptimizer {
    
    private final double tolerance;
    private final int maxIterations;
    private final double initialStepSize;
    private final ProgressReporter progressReporter;
    private final Random random;
    
    /**
     * Creates a new COBYLA optimizer.
     */
    public COBYLAOptimizer() {
        this(VQEConstants.COByla_TOLERANCE, VQEConstants.COByla_MAX_ITERATIONS, VQEConstants.COByla_INITIAL_STEP_SIZE);
    }
    
    /**
     * Creates a new COBYLA optimizer with custom parameters.
     */
    public COBYLAOptimizer(double tolerance, int maxIterations, double initialStepSize) {
        this.tolerance = tolerance;
        this.maxIterations = maxIterations;
        this.initialStepSize = initialStepSize;
        this.progressReporter = new ProgressReporter(false, false, false);
        this.random = new Random(VQEConstants.RANDOM_SEED);
    }
    
    /**
     * Optimizes parameters using COBYLA algorithm.
     * 
     * @param initialParameters Initial parameter values
     * @param objectiveFunction Function to minimize
     * @return Optimized parameters
     */
    public double[] optimize(double[] initialParameters, ObjectiveFunction objectiveFunction) {
        return optimize(initialParameters, objectiveFunction, null);
    }
    
    /**
     * Optimizes parameters using COBYLA algorithm with iteration callback.
     * 
     * @param initialParameters Initial parameter values
     * @param objectiveFunction Function to minimize
     * @param callback Optional callback for iteration updates
     * @return Optimized parameters
     */
    public double[] optimize(double[] initialParameters, ObjectiveFunction objectiveFunction, IterationCallback callback) {
        int numParameters = initialParameters.length;
        double[] currentParameters = initialParameters.clone();
        double currentValue = objectiveFunction.evaluate(currentParameters);
        
        // Initialize trust region
        double trustRadius = initialStepSize;
        double[] trustRegionLower = new double[numParameters];
        double[] trustRegionUpper = new double[numParameters];
        
        // Storage for optimization history
        List<Double> valueHistory = new ArrayList<>();
        List<double[]> parameterHistory = new ArrayList<>();
        
        valueHistory.add(currentValue);
        parameterHistory.add(currentParameters.clone());
        
        long startTime = System.currentTimeMillis();
        long iterationStartTime = startTime;
        if (!progressReporter.isQuietMode()) {
            System.out.println("Starting COBYLA optimization...");
            System.out.println("Initial value: " + currentValue);
        }
        
        for (int iteration = 0; iteration < maxIterations; iteration++) {
            iterationStartTime = System.currentTimeMillis();
            // Build linear approximation around current point
            LinearApproximation approximation = buildLinearApproximation(
                currentParameters, objectiveFunction, trustRadius);
            
            // Solve linearized subproblem
            double[] trialParameters = solveLinearSubproblem(
                currentParameters, approximation, trustRadius);
            
            double trialValue = objectiveFunction.evaluate(trialParameters);
            
            // Compute actual vs predicted reduction
            double predictedReduction = currentValue - approximation.predict(trialParameters);
            double actualReduction = currentValue - trialValue;
            double ratio = predictedReduction > 0 ? actualReduction / predictedReduction : 0;
            
            // Update trust region based on performance
            if (ratio < 0.1) {
                trustRadius *= 0.5;  // Less aggressive shrinking
            } else if (ratio > 0.75) {
                trustRadius = Math.min(trustRadius * 1.5, initialStepSize * 10.0);
            }
            
            // Accept or reject trial point
            if (ratio > 0) {
                currentParameters = trialParameters;
                currentValue = trialValue;
            }
            
            // Store history
            valueHistory.add(currentValue);
            parameterHistory.add(currentParameters.clone());
            
            // Report progress
            if (iteration % 10 == 0 || iteration == maxIterations - 1) {
                progressReporter.reportIteration(iteration + 1, currentValue, trustRadius);
            }
            
            // Call iteration callback if provided
            if (callback != null) {
                long iterationTime = System.currentTimeMillis() - iterationStartTime;
                callback.onIteration(iteration + 1, currentValue, currentParameters, trustRadius, iterationTime);
            }
            
            // Check convergence
            if (trustRadius < tolerance) {
                if (!progressReporter.isQuietMode()) {
                    System.out.println("Converged: trust radius below tolerance");
                }
                break;
            }

            if (Math.abs(actualReduction) < tolerance) {
                if (!progressReporter.isQuietMode()) {
                    System.out.println("Converged: improvement below tolerance");
                }
                break;
            }
        }
        
        // Report final results
        progressReporter.reportFinalResults(currentValue, valueHistory.size(), 
            currentValue, System.currentTimeMillis() - startTime);
        
        return currentParameters;
    }
    
    /**
     * Interface for iteration callbacks.
     */
    public interface IterationCallback {
        void onIteration(int iteration, double energy, double[] parameters, 
                        double trustRadius, double executionTimeMs);
    }
    
    /**
     * Builds linear approximation of objective function.
     */
    private LinearApproximation buildLinearApproximation(double[] center, 
            ObjectiveFunction objectiveFunction, double trustRadius) {
        
        int numParameters = center.length;
        double[] gradient = new double[numParameters];
        double baseValue = objectiveFunction.evaluate(center);
        
        // Finite difference approximation of gradient
        for (int i = 0; i < numParameters; i++) {
            double[] perturbed = center.clone();
            double delta = Math.max(trustRadius * 0.1, VQEConstants.PARAMETER_EPSILON);
            perturbed[i] += delta;
            gradient[i] = (objectiveFunction.evaluate(perturbed) - baseValue) / delta;
        }
        
        return new LinearApproximation(center, gradient, baseValue);
    }
    
    /**
     * Solves linearized subproblem using simple gradient descent.
     */
    private double[] solveLinearSubproblem(double[] currentParameters, 
            LinearApproximation approximation, double trustRadius) {
        
        int numParameters = currentParameters.length;
        double[] result = currentParameters.clone();
        
        // Simple gradient descent step within trust region
        double stepSize = trustRadius * 0.5;
        for (int i = 0; i < numParameters; i++) {
            result[i] -= stepSize * approximation.gradient[i];
            
            // Project back into trust region
            double distance = Math.abs(result[i] - currentParameters[i]);
            if (distance > trustRadius) {
                result[i] = currentParameters[i] + Math.signum(result[i] - currentParameters[i]) * trustRadius;
            }
        }
        
        return result;
    }
    
    /**
     * Interface for objective functions.
     */
    public interface ObjectiveFunction {
        double evaluate(double[] parameters);
    }
    
    /**
     * Linear approximation of objective function.
     */
    private static class LinearApproximation {
        final double[] center;
        final double[] gradient;
        final double baseValue;
        
        LinearApproximation(double[] center, double[] gradient, double baseValue) {
            this.center = center;
            this.gradient = gradient;
            this.baseValue = baseValue;
        }
        
        double predict(double[] point) {
            double result = baseValue;
            for (int i = 0; i < center.length; i++) {
                result += gradient[i] * (point[i] - center[i]);
            }
            return result;
        }
    }
}