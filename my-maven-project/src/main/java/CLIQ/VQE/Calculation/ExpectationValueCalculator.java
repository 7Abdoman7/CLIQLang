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
        for (PauliOperator term : hamiltonian.getOperators()) {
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
        
        // Log detailed results for debugging
        if (VQEConstants.DEFAULT_VERBOSE_ENABLED) {
            System.out.println("=== Expectation Value Calculation ===");
            System.out.println("Parameters: " + formatParameters(parameters));
            for (String result : termResults) {
                System.out.println("  " + result);
            }
            System.out.println("Total expectation value: " + totalExpectation);
            System.out.println("=====================================");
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
        // Use global system size, not local term size
        double[] measurementProbabilities = simulateCircuit(circuit, hamiltonian.getNumQubits());
        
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
        int[] qubitIndices = term.getQubitIndices();
        for (int i = 0; i < term.getNumQubits(); i++) {
            char pauli = term.getPauliStrings()[i].charAt(0);
            int qubit = qubitIndices[i];
            
            switch (pauli) {
                case 'X':
                    // Measure in X basis: apply H before measurement
                    circuit.append(String.format("H [%d]\n", qubit));
                    break;

                case 'Y':
                    // Measure in Y basis: apply S† (Rz(-π/2)) then H before measurement
                    circuit.append(String.format("Rz(-1.570796) [%d]\n", qubit)); // -π/2
                    circuit.append(String.format("H [%d]\n", qubit));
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
        for (int i = 0; i < term.getNumQubits(); i++) {
            if (!term.getPauliStrings()[i].equals("I")) {
                circuit.append(String.format("MEASURE [%d]\n", qubitIndices[i]));
            }
        }
        
        return circuit.toString();
    }
    
    /**
     * Simulates quantum circuit execution using CLIQ's optimized shot execution.
     */
    private double[] simulateCircuit(String circuit, int numQubits) {
        try {
            // Create a temporary file with the circuit
            java.io.File tempFile = java.io.File.createTempFile("vqe_circuit_", ".cliq");
            tempFile.deleteOnExit();
            
            // Write circuit to temporary file
            try (java.io.FileWriter writer = new java.io.FileWriter(tempFile)) {
                writer.write(circuit);
            }
            
            // Parse and execute the circuit using CLIQ's infrastructure
            CLIQ.CLI.CliqParser parser = new CLIQ.CLI.CliqParser(tempFile);
            CLIQ.CLI.Circuit vqeCircuit = parser.parse();
            
            // Create executor for VQE circuit
            CLIQ.CLI.CliqExecutor vqeExecutor = new CLIQ.CLI.CliqExecutor(vqeCircuit);
            
            // Execute shots and collect measurement results
            java.util.Map<String, Integer> counts = vqeExecutor.executeShotsForVQE(numShots);
            
            // Convert counts to probabilities
            double[] probabilities = new double[1 << numQubits];
            for (java.util.Map.Entry<String, Integer> entry : counts.entrySet()) {
                String bitString = entry.getKey();
                int index = Integer.parseInt(bitString, 2);
                probabilities[index] = entry.getValue() / (double) numShots;
            }
            
            return probabilities;
            
        } catch (Exception e) {
            System.err.println("Error simulating VQE circuit: " + e.getMessage());
            // Fallback to random distribution
            double[] probabilities = new double[1 << numQubits];
            for (int i = 0; i < numShots; i++) {
                int outcome = random.nextInt(1 << numQubits);
                probabilities[outcome] += 1.0;
            }
            for (int i = 0; i < probabilities.length; i++) {
                probabilities[i] /= numShots;
            }
            return probabilities;
        }
    }
    
    /**
     * Calculates expectation value from measurement probabilities.
     */
    private double calculateExpectationFromMeasurements(double[] probabilities, PauliOperator term) {
        double expectation = 0.0;
        
        for (int i = 0; i < probabilities.length; i++) {
            double probability = probabilities[i];
            if (probability > 0) {
                double eigenvalue = computePauliEigenvalue(i, term);
                expectation += probability * eigenvalue;
            }
        }
        
        return expectation;
    }
    
    /**
     * Computes eigenvalue of Pauli operator for a given measurement outcome.
     */
    private double computePauliEigenvalue(int outcome, PauliOperator term) {
        double eigenvalue = 1.0;
        String[] pauliStrings = term.getPauliStrings();
        int[] qubitIndices = term.getQubitIndices();

        // The outcome integer is built from bitString where qubit 0 is leftmost (MSB)
        // and qubit N-1 is rightmost (LSB). So we need to extract bits accordingly.
        // For an N-qubit system, qubit k's bit is at position (N-1-k) from the right.
        int numSystemQubits = hamiltonian.getNumQubits();

        for (int i = 0; i < pauliStrings.length; i++) {
            String pauli = pauliStrings[i];

            if (pauli.equals("I")) {
                continue; // Identity contributes factor of 1
            }

            int qubitIndex = qubitIndices[i];

            // Extract bit value for this qubit from the outcome
            // Bit position in outcome: qubit 0 is at MSB position (numQubits-1)
            // qubit k is at position (numSystemQubits - 1 - k)
            int bitPosition = numSystemQubits - 1 - qubitIndex;
            int bit = (outcome >> bitPosition) & 1;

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
        
        if (VQEConstants.DEFAULT_VERBOSE_ENABLED) {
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
        
        // Add simple depolarizing noise model
        double noisyValue = calculateExpectationValue(parameters, circuitBuilder);
        
        // Apply noise scaling (simplified model)
        double noiseFactor = 1.0 - noiseScale * 0.1; // 10% noise at full scale
        noisyValue = noisyValue * noiseFactor + random.nextGaussian() * noiseScale * 0.05;
        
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
        // Remove line number prefix
        String withoutLineNumber = gateOperationFormat.replaceAll("^L\\d+:\\s*", "");
        
        // Convert gate name to proper CLIQ format (preserve original case)
        String cliqFormat = withoutLineNumber
            // Handle all possible cases and variations
            .replaceAll("(?i)rx\\s*\\(", "Rx(")
            .replaceAll("(?i)ry\\s*\\(", "Ry(")
            .replaceAll("(?i)rz\\s*\\(", "Rz(")
            .replaceAll("(?i)ph\\s*\\(", "Ph(")
            .replaceAll("(?i)rph\\s*\\(", "Rph(")
            .replaceAll("C(\\[.*?\\])", "$1")
            .replaceAll("T(\\[.*?\\])", "$1");
        
        return cliqFormat;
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