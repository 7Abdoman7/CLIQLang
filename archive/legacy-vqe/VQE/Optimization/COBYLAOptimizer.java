package CLIQ.VQE.Optimization;

import CLIQ.VQE.Utils.VQEConstants;
import CLIQ.VQE.Utils.ProgressReporter;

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
        this.tolerance = VQEConstants.COByla_TOLERANCE;
        this.maxIterations = VQEConstants.COByla_MAX_ITERATIONS;
        this.initialStepSize = VQEConstants.COByla_INITIAL_STEP_SIZE;
        this.progressReporter = new ProgressReporter();
        this.random = new Random(VQEConstants.RANDOM_SEED);
    }
    
    /**
     * Creates a new COBYLA optimizer with custom parameters.
     */
    public COBYLAOptimizer(double tolerance, int maxIterations, double initialStepSize) {
        this.tolerance = tolerance;
        this.maxIterations = maxIterations;
        this.initialStepSize = initialStepSize;
        this.progressReporter = new ProgressReporter();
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
        
        System.out.println("Starting COBYLA optimization...");
        System.out.println("Initial value: " + currentValue);
        
        for (int iteration = 0; iteration < maxIterations; iteration++) {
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
            if (ratio < 0.25) {
                trustRadius *= 0.8; // Even less aggressive reduction
                // Ensure trust radius doesn't go below minimum
                trustRadius = Math.max(trustRadius, 0.01);
            } else if (ratio > 0.75 && Math.abs(actualReduction - predictedReduction) < 0.1) {
                trustRadius = Math.min(trustRadius * 2.0, initialStepSize * 10.0);
            }
            
            // Accept or reject trial point
            if (ratio > 0) {
                currentParameters = trialParameters;
                currentValue = trialValue;
            }
            
            // Store history
            valueHistory.add(currentValue);
            parameterHistory.add(currentParameters.clone());
            
            // Report progress (reduced frequency for speed)
            if (iteration % 50 == 0 || iteration == maxIterations - 1) {
                progressReporter.reportProgress(iteration + 1, maxIterations, currentValue, 
                    currentParameters, trustRadius);
            }
            
            // Check convergence
            if (trustRadius < tolerance) {
                System.out.println("Converged: trust radius below tolerance");
                break;
            }
            
            if (Math.abs(actualReduction) < tolerance) {
                System.out.println("Converged: improvement below tolerance");
                break;
            }
        }
        
        // Report final results
        progressReporter.reportFinalResults(currentValue, currentParameters, valueHistory.size());
        
        return currentParameters;
    }
    
    /**
     * Builds linear approximation of objective function with enhanced gradient calculation.
     */
    private LinearApproximation buildLinearApproximation(double[] center, 
            ObjectiveFunction objectiveFunction, double trustRadius) {
        
        int numParameters = center.length;
        double[] gradient = new double[numParameters];
        double baseValue = objectiveFunction.evaluate(center);
        
        // Enhanced finite difference approximation of gradient
        double delta = Math.max(trustRadius * 0.1, VQEConstants.PARAMETER_EPSILON);
        
        // Use central differences for better accuracy
        for (int i = 0; i < numParameters; i++) {
            double[] perturbedPlus = center.clone();
            double[] perturbedMinus = center.clone();
            
            perturbedPlus[i] += delta;
            perturbedMinus[i] -= delta;
            
            double valuePlus = objectiveFunction.evaluate(perturbedPlus);
            double valueMinus = objectiveFunction.evaluate(perturbedMinus);
            
            // Central difference: (f(x+h) - f(x-h)) / (2h)
            gradient[i] = (valuePlus - valueMinus) / (2.0 * delta);
            
            // Add small random perturbation to avoid getting stuck
            if (Math.abs(gradient[i]) < VQEConstants.PARAMETER_EPSILON) {
                gradient[i] += (random.nextGaussian() * 0.001);
            }
        }
        
        return new LinearApproximation(center, gradient, baseValue);
    }
    
    /**
     * Solves linearized subproblem using enhanced gradient descent.
     */
    private double[] solveLinearSubproblem(double[] currentParameters, 
            LinearApproximation approximation, double trustRadius) {
        
        int numParameters = currentParameters.length;
        double[] result = currentParameters.clone();
        
        // Adaptive step size based on gradient magnitude
        double gradientMagnitude = 0.0;
        for (double grad : approximation.gradient) {
            gradientMagnitude += grad * grad;
        }
        gradientMagnitude = Math.sqrt(gradientMagnitude);
        
        // Use smaller step size for large gradients, larger for small gradients
        double adaptiveStepSize = trustRadius * 0.3; // Reduced from 0.5 for stability
        if (gradientMagnitude > 1.0) {
            adaptiveStepSize = trustRadius * 0.1;
        } else if (gradientMagnitude < 0.1) {
            adaptiveStepSize = trustRadius * 0.5;
        }
        
        // Apply gradient descent with bounds checking
        for (int i = 0; i < numParameters; i++) {
            double proposedValue = result[i] - adaptiveStepSize * approximation.gradient[i];
            
            // Ensure parameters stay within reasonable bounds [-2π, 2π]
            double maxValue = 2.0 * Math.PI;
            double minValue = -2.0 * Math.PI;
            proposedValue = Math.max(minValue, Math.min(maxValue, proposedValue));
            
            // Project back into trust region
            double distance = Math.abs(proposedValue - currentParameters[i]);
            if (distance <= trustRadius) {
                result[i] = proposedValue;
            } else {
                // Move to trust region boundary in gradient direction
                double direction = Math.signum(-approximation.gradient[i]);
                result[i] = currentParameters[i] + direction * trustRadius;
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