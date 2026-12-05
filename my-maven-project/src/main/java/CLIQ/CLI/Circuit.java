package CLIQ.CLI;

import Engine.Matrix;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class Circuit {
    private final List<GateOperation> operations;
    private final Map<String, Matrix> customMatrices;
    private final int qubitCount;
    private final double noiseDepolarization;
    private final double gateFidelity;
    private final double dampingProbability;
    private final double phaseFlipProbability;
    private final double bitFlipProbability;
    private final double measurementError;

    public Circuit(List<GateOperation> operations, Map<String, Matrix> customMatrices, int qubitCount) {
        this(operations, customMatrices, qubitCount, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0);
    }

    public Circuit(List<GateOperation> operations, Map<String, Matrix> customMatrices, int qubitCount,
                  double noiseDepolarization, double gateFidelity, double dampingProbability) {
        this(operations, customMatrices, qubitCount, noiseDepolarization, gateFidelity, dampingProbability, 0.0, 0.0, 0.0);
    }

    public Circuit(List<GateOperation> operations, Map<String, Matrix> customMatrices, int qubitCount,
                  double noiseDepolarization, double gateFidelity, double dampingProbability,
                  double phaseFlipProbability, double bitFlipProbability, double measurementError) {
        this.operations = Collections.unmodifiableList(new ArrayList<>(operations));
        this.customMatrices = Collections.unmodifiableMap(new LinkedHashMap<>(customMatrices));
        this.qubitCount = qubitCount;
        this.noiseDepolarization = Math.max(0.0, Math.min(1.0, noiseDepolarization));
        this.gateFidelity = Math.max(0.0, Math.min(1.0, gateFidelity));
        this.dampingProbability = Math.max(0.0, Math.min(1.0, dampingProbability));
        this.phaseFlipProbability = Math.max(0.0, Math.min(1.0, phaseFlipProbability));
        this.bitFlipProbability = Math.max(0.0, Math.min(1.0, bitFlipProbability));
        this.measurementError = Math.max(0.0, Math.min(1.0, measurementError));
    }

    public List<GateOperation> getOperations() {
        return operations;
    }

    public Map<String, Matrix> getCustomMatrices() {
        return customMatrices;
    }

    public int getQubitCount() {
        return qubitCount;
    }

    public double getNoiseDepolarization() {
        return noiseDepolarization;
    }

    public double getGateFidelity() {
        return gateFidelity;
    }

    public double getDampingProbability() {
        return dampingProbability;
    }

    public double getPhaseFlipProbability() {
        return phaseFlipProbability;
    }

    public double getBitFlipProbability() {
        return bitFlipProbability;
    }

    public double getMeasurementError() {
        return measurementError;
    }

    public boolean hasNoiseConfiguration() {
        return noiseDepolarization != 0.0 || gateFidelity != 1.0 || dampingProbability != 0.0 ||
               phaseFlipProbability != 0.0 || bitFlipProbability != 0.0 || measurementError != 0.0;
    }
    
    /**
     * Check if circuit is strictly noiseless (optimized for shot execution)
     * Returns true only if all noise parameters are at their ideal values
     */
    public boolean isStrictlyNoiseless() {
        return noiseDepolarization == 0.0 && 
               gateFidelity == 1.0 && 
               dampingProbability == 0.0 &&
               phaseFlipProbability == 0.0 && 
               bitFlipProbability == 0.0 && 
               measurementError == 0.0;
    }
    
    /**
     * Check if circuit has any noise (alias for hasNoiseConfiguration)
     */
    public boolean hasNoise() {
        return hasNoiseConfiguration();
    }
    
    /**
     * Get noise model for the circuit
     */
    public NoiseModel getNoiseModel() {
        if (!hasNoise()) {
            return null;
        }
        
        return new NoiseModel(
            noiseDepolarization,
            gateFidelity,
            dampingProbability,
            phaseFlipProbability,
            bitFlipProbability,
            measurementError
        );
    }
    
    /**
     * Check if circuit contains any measurement operations
     * Returns true if any operation is a measurement
     */
    public boolean hasMeasurements() {
        for (GateOperation op : operations) {
            if ("MEASUREMENT".equals(op.getGateName())) {
                return true;
            }
        }
        return false;
    }
    
    /**
     * Simple noise model class
     */
    public static class NoiseModel {
        public final double depolarization;
        public final double gateFidelity;
        public final double damping;
        public final double phaseFlip;
        public final double bitFlip;
        public final double measurementError;
        
        public NoiseModel(double depolarization, double gateFidelity, double damping,
                         double phaseFlip, double bitFlip, double measurementError) {
            this.depolarization = depolarization;
            this.gateFidelity = gateFidelity;
            this.damping = damping;
            this.phaseFlip = phaseFlip;
            this.bitFlip = bitFlip;
            this.measurementError = measurementError;
        }
    }
}