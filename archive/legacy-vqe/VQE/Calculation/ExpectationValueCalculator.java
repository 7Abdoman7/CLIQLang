package CLIQ.VQE.Calculation;

import CLIQ.VQE.Hamiltonian.Hamiltonian;
import CLIQ.VQE.Hamiltonian.PauliOperator;
import CLIQ.VQE.Core.ParameterizedGate;
import CLIQ.VQE.Utils.VQEConstants;

import java.util.ArrayList;
import java.util.List;
import java.util.Random;

/**
 * Calculates expectation values for VQE optimization.
 * Computes ⟨ψ(θ)|H|ψ(θ)⟩ with noise-aware optimization.
 */
public class ExpectationValueCalculator {
    
    private final Hamiltonian hamiltonian;
    private final int numShots;
    private final boolean enableNoiseMitigation;
    private final Random random;
    
    /**
     * Creates a new expectation value calculator.
     */
    public ExpectationValueCalculator(Hamiltonian hamiltonian) {
        this.hamiltonian = hamiltonian;
        this.numShots = VQEConstants.DEFAULT_NUM_SHOTS;
        this.enableNoiseMitigation = VQEConstants.ENABLE_NOISE_MITIGATION;
        this.random = new Random(VQEConstants.RANDOM_SEED);
    }
    
    /**
     * Creates a new expectation value calculator with custom settings.
     */
    public ExpectationValueCalculator(Hamiltonian hamiltonian, int numShots, 
            boolean enableNoiseMitigation) {
        this.hamiltonian = hamiltonian;
        this.numShots = numShots;
        this.enableNoiseMitigation = enableNoiseMitigation;
        this.random = new Random(VQEConstants.RANDOM_SEED);
    }
    
    /**
     * Calculates expectation value ⟨ψ(θ)|H|ψ(θ)⟩.
     * 
     * @param parameters Circuit parameters
     * @param circuitBuilder Function to build quantum circuit with parameters
     * @return Expectation value
     */
    public double calculateExpectationValue(double[] parameters, 
            CircuitBuilder circuitBuilder) {
        
        double totalExpectation = 0.0;
        List<String> termResults = new ArrayList<>();
        
        // Calculate expectation value for each Pauli term
        for (PauliOperator term : hamiltonian.getTerms()) {
            double termExpectation = calculateTermExpectation(parameters, term, circuitBuilder);
            double weightedExpectation = term.getCoefficient() * termExpectation;
            
            totalExpectation += weightedExpectation;
            
            termResults.add(String.format("Term: %s, Coeff: %.6f, Exp: %.6f, Weighted: %.6f",
                term.toString(), term.getCoefficient(), termExpectation, weightedExpectation));
        }
        
        // Apply noise mitigation if enabled
        if (enableNoiseMitigation) {
            totalExpectation = applyNoiseMitigation(totalExpectation, parameters, circuitBuilder);
        }
        
        // Log detailed results for debugging (disabled for speed)
        if (VQEConstants.ENABLE_DEBUG) {
            System.out.println("EVC: " + totalExpectation); // Compact debug output
        }
        
        return totalExpectation;
    }
    
    /**
     * Calculates expectation value for a single Pauli term.
     */
    private double calculateTermExpectation(double[] parameters, PauliOperator term, 
            CircuitBuilder circuitBuilder) {
        
        // Build circuit for this term
        String circuit = buildTermCircuit(parameters, term, circuitBuilder);
        
        // Simulate circuit execution
        double[] measurementProbabilities = simulateCircuit(circuit, term.getNumQubits());
        
        // Calculate expectation value from measurement results
        return calculateExpectationFromMeasurements(measurementProbabilities, term);
    }
    
    /**
     * Builds quantum circuit for measuring a specific Pauli term.
     */
    private String buildTermCircuit(double[] parameters, PauliOperator term, 
            CircuitBuilder circuitBuilder) {
        
        StringBuilder circuit = new StringBuilder();
        
        // Add initial state preparation circuit
        String preparationCircuit = circuitBuilder.buildCircuit(parameters);
        // Convert from GateOperation format to CLIQ format
        String cliqFormatCircuit = convertToCLIQFormat(preparationCircuit);
        circuit.append(cliqFormatCircuit);
        if (!cliqFormatCircuit.endsWith("\n")) {
            circuit.append("\n");
        }
        
        // Add basis change gates for Pauli measurement
        for (int qubit = 0; qubit < term.getNumQubits(); qubit++) {
            char pauli = term.getPauliString().charAt(qubit);
            
            switch (pauli) {
                case 'X':
                    // Measure in X basis: apply H before measurement
                    circuit.append(String.format("H [%d]\n", qubit));
                    break;
                case 'Y':
                    // Measure in Y basis: apply S† then H before measurement
                    // S† = S³ (S gate applied 3 times) since S† = exp(-iπ/4) and S = exp(iπ/4)
                    circuit.append(String.format("S [%d]\nS [%d]\nS [%d]\nH [%d]\n", 
                        qubit, qubit, qubit, qubit));
                    break;
                case 'Z':
                    // Measure in Z basis: no change needed
                    break;
                case 'I':
                    // Identity: no measurement needed
                    break;
            }
        }
        
        // Add measurement operations
        for (int qubit = 0; qubit < term.getNumQubits(); qubit++) {
            if (term.getPauliString().charAt(qubit) != 'I') {
                circuit.append(String.format("MEASURE [%d]\n", qubit));
            }
        }
        
        return circuit.toString();
    }
    
    /**
     * Simulates quantum circuit execution with parameter-dependent behavior.
     */
    private double[] simulateCircuit(String circuit, int numQubits) {
        // Parse circuit to extract rotation angles
        double[] rotationAngles = extractRotationAngles(circuit);
        
        double[] probabilities = new double[1 << numQubits];
        
        // Simple quantum state simulation based on rotation angles
        if (numQubits == 1) {
            probabilities = simulateOneQubitCircuit(rotationAngles);
        } else if (numQubits == 2) {
            probabilities = simulateTwoQubitCircuit(rotationAngles);
        } else {
            // For more qubits, use simplified model
            probabilities = simulateMultiQubitCircuit(rotationAngles, numQubits);
        }
        
        // Add some noise to make it more realistic
        addSimulationNoise(probabilities);
        
        return probabilities;
    }
    
    /**
     * Extracts rotation angles from circuit string.
     */
    private double[] extractRotationAngles(String circuit) {
        java.util.List<Double> angles = new java.util.ArrayList<>();
        
        // Look for rotation gates with parameters
        String[] lines = circuit.split("\n");
        for (String line : lines) {
            line = line.trim();
            if (line.contains("Ry(") || line.contains("RX(") || line.contains("RZ(")) {
                // Extract angle from parentheses
                int start = line.indexOf('(');
                int end = line.indexOf(')');
                if (start != -1 && end != -1 && end > start) {
                    try {
                        String angleStr = line.substring(start + 1, end);
                        double angle = Double.parseDouble(angleStr);
                        angles.add(angle);
                    } catch (NumberFormatException e) {
                        // Skip invalid angles
                    }
                }
            }
        }
        
        // Convert to array
        double[] result = new double[angles.size()];
        for (int i = 0; i < angles.size(); i++) {
            result[i] = angles.get(i);
        }
        
        return result;
    }
    
    /**
     * Simulates single-qubit circuit with rotation angles.
     */
    private double[] simulateOneQubitCircuit(double[] angles) {
        double[] probabilities = new double[2]; // |0⟩ and |1⟩ states
        
        if (angles.length == 0) {
            // No rotation, equal superposition or basis state
            probabilities[0] = 1.0;
            probabilities[1] = 0.0;
        } else {
            // Apply rotation and compute measurement probabilities
            double angle = angles[0]; // Use first rotation angle
            
            // For Ry rotation: |ψ⟩ = cos(θ/2)|0⟩ + sin(θ/2)|1⟩
            // Measurement probabilities: P(0) = cos²(θ/2), P(1) = sin²(θ/2)
            double halfAngle = angle / 2.0;
            probabilities[0] = Math.cos(halfAngle) * Math.cos(halfAngle);
            probabilities[1] = Math.sin(halfAngle) * Math.sin(halfAngle);
        }
        
        return probabilities;
    }
    
    /**
     * Simulates two-qubit circuit (simplified).
     */
    private double[] simulateTwoQubitCircuit(double[] angles) {
        double[] probabilities = new double[4]; // |00⟩, |01⟩, |10⟩, |11⟩
        
        if (angles.length < 2) {
            // Not enough angles, start with |00⟩
            probabilities[0] = 1.0;
            probabilities[1] = 0.0;
            probabilities[2] = 0.0;
            probabilities[3] = 0.0;
        } else {
            // Simplified two-qubit simulation
            double angle1 = angles[0];
            double angle2 = angles[1];
            
            // Create entangled-like state based on angles
            double prob1 = Math.cos(angle1 / 2.0);
            double prob2 = Math.cos(angle2 / 2.0);
            
            probabilities[0] = prob1 * prob1 * 0.25; // |00⟩
            probabilities[1] = prob1 * (1 - prob2) * 0.25; // |01⟩
            probabilities[2] = (1 - prob1) * prob2 * 0.25; // |10⟩
            probabilities[3] = (1 - prob1) * (1 - prob2) * 0.25; // |11⟩
        }
        
        return probabilities;
    }
    
    /**
     * Simulates multi-qubit circuit (simplified model).
     */
    private double[] simulateMultiQubitCircuit(double[] angles, int numQubits) {
        int dimension = 1 << numQubits;
        double[] probabilities = new double[dimension];
        
        // Start with |00...0⟩ state
        probabilities[0] = 1.0;
        
        // Apply rotations to create superposition
        if (angles.length > 0) {
            double totalRotation = 0.0;
            for (double angle : angles) {
                totalRotation += angle;
            }
            
            // Distribute probability based on total rotation
            double baseProb = Math.cos(totalRotation / 2.0);
            double remainingProb = 1.0 - baseProb;
            
            probabilities[0] = baseProb * baseProb;
            double distributedProb = remainingProb / (dimension - 1);
            for (int i = 1; i < dimension; i++) {
                probabilities[i] = distributedProb;
            }
        }
        
        return probabilities;
    }
    
    /**
     * Adds realistic noise to simulation results.
     */
    private void addSimulationNoise(double[] probabilities) {
        // Add small random noise to simulate shot noise
        for (int i = 0; i < probabilities.length; i++) {
            double noise = (random.nextGaussian() * 0.01); // 1% noise
            probabilities[i] += noise;
        }
        
        // Renormalize to ensure probabilities sum to 1
        double sum = 0.0;
        for (double p : probabilities) {
            sum += p;
        }
        
        if (sum > 0) {
            for (int i = 0; i < probabilities.length; i++) {
                probabilities[i] /= sum;
            }
        }
    }
    
    /**
     * Calculates expectation value from measurement probabilities.
     */
    private double calculateExpectationFromMeasurements(double[] probabilities, PauliOperator term) {
        double expectation = 0.0;
        String pauliString = term.getPauliString();
        
        for (int i = 0; i < probabilities.length; i++) {
            double probability = probabilities[i];
            double eigenvalue = computePauliEigenvalue(i, pauliString);
            expectation += probability * eigenvalue;
        }
        
        return expectation;
    }
    
    /**
     * Computes eigenvalue of Pauli operator for a given measurement outcome.
     */
    private double computePauliEigenvalue(int outcome, String pauliString) {
        double eigenvalue = 1.0;
        
        for (int qubit = 0; qubit < pauliString.length(); qubit++) {
            char pauli = pauliString.charAt(qubit);
            
            if (pauli == 'I') {
                continue; // Identity contributes factor of 1
            }
            
            // Extract bit value for this qubit
            int bit = (outcome >> qubit) & 1;
            
            // Pauli Z eigenvalues: |0⟩ → +1, |1⟩ → -1
            // For X and Y, we've rotated to Z basis, so same logic applies
            double qubitEigenvalue = (bit == 0) ? 1.0 : -1.0;
            eigenvalue *= qubitEigenvalue;
        }
        
        return eigenvalue;
    }
    
    /**
     * Applies noise mitigation techniques.
     */
    private double applyNoiseMitigation(double rawExpectation, double[] parameters, 
            CircuitBuilder circuitBuilder) {
        
        // Simple error mitigation: apply Richardson extrapolation
        double[] noiseLevels = {1.0, 0.5, 0.25}; // Different noise scaling factors
        double[] extrapolatedValues = new double[noiseLevels.length];
        
        for (int i = 0; i < noiseLevels.length; i++) {
            // Simulate noisy expectation value at different noise levels
            double noisyValue = simulateNoisyExpectation(parameters, circuitBuilder, noiseLevels[i]);
            extrapolatedValues[i] = noisyValue;
        }
        
        // Linear extrapolation to zero noise
        double mitigatedValue = richardsonExtrapolation(extrapolatedValues, noiseLevels);
        
        if (VQEConstants.ENABLE_DEBUG) {
            System.out.println("Noise mitigation:");
            System.out.println("  Raw value: " + rawExpectation);
            System.out.println("  Mitigated value: " + mitigatedValue);
        }
        
        return mitigatedValue;
    }
    
    /**
     * Simulates noisy expectation value.
     */
    private double simulateNoisyExpectation(double[] parameters, CircuitBuilder circuitBuilder, 
            double noiseScale) {
        
        // Calculate the raw expectation value without noise mitigation to avoid recursion
        double totalExpectation = 0.0;
        
        // Calculate expectation value for each Pauli term (optimized for speed)
        for (PauliOperator term : hamiltonian.getTerms()) {
            double termExpectation = calculateTermExpectation(parameters, term, circuitBuilder);
            totalExpectation += term.getCoefficient() * termExpectation;
        }
        
        // Apply noise scaling (simplified model)
        double noiseFactor = 1.0 - noiseScale * 0.1; // 10% noise at full scale
        double noisyValue = totalExpectation * noiseFactor + random.nextGaussian() * noiseScale * 0.05;
        
        return noisyValue;
    }
    
    /**
     * Performs Richardson extrapolation to zero noise.
     */
    private double richardsonExtrapolation(double[] values, double[] noiseLevels) {
        // Simple linear extrapolation: y(0) = y1 - (y2 - y1) * (x1 / (x2 - x1))
        if (values.length >= 2) {
            double y1 = values[0]; // Value at noise level 1
            double y2 = values[1]; // Value at noise level 0.5
            double x1 = noiseLevels[0];
            double x2 = noiseLevels[1];
            
            return y1 - (y2 - y1) * (x1 / (x2 - x1));
        }
        
        return values[0]; // Fallback to first value
    }
    
    /**
     * Converts GateOperation format to CLIQ format.
     * Example: "L1: Rx(0.000000) C[] T[0]" -> "RX(0.000000) [0]"
     */
    private String convertToCLIQFormat(String gateOperationFormat) {
        // Split into lines and process each line individually
        String[] lines = gateOperationFormat.split("\n");
        StringBuilder result = new StringBuilder();
        
        for (int i = 0; i < lines.length; i++) {
            String line = lines[i].trim();
            if (line.isEmpty()) continue;
            
            // Remove line number prefix (only once per line)
            String withoutLineNumber = line.replaceAll("^L\\d+:\\s*", "");
            
            // Remove any remaining duplicate line number prefixes
            withoutLineNumber = withoutLineNumber.replaceAll("L\\d+:\\s*", "");
            
            // Convert gate name to uppercase and fix spacing
            String cliqFormat = withoutLineNumber
                .replaceAll("Rx\\s*\\(", "RX(")
                .replaceAll("Ry\\s*\\(", "RY(")
                .replaceAll("Rz\\s*\\(", "RZ(")
                .replaceAll("Ph\\s*\\(", "PH(")
                .replaceAll("Rph\\s*\\(", "RPH(")
                .replaceAll("C\\[\\]\\s*T", "")
                .replaceAll("T\\s*\\[", "[");
            
            result.append(cliqFormat);
            
            // Add newline if not the last line
            if (i < lines.length - 1) {
                result.append("\n");
            }
        }
        
        return result.toString();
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
     * Interface for building quantum circuits.
     */
    public interface CircuitBuilder {
        String buildCircuit(double[] parameters);
    }
}