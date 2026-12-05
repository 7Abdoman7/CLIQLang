package Engine;

import static Engine.Complex.*;

/**
 * Sparse quantum state representation for large systems.
 * Only stores non-zero amplitudes to save memory.
 */
public class SparseQuantumState {
    
    private int stateSize;
    private Complex[] amplitudes;
    private int[] indices;
    private int size;
    private double sparsityThreshold;
    
    public SparseQuantumState(int stateSize) {
        this.stateSize = stateSize;
        this.amplitudes = new Complex[Math.min(stateSize / 100, 10000)]; // Estimate non-zero elements
        this.indices = new int[amplitudes.length];
        this.size = 0;
        this.sparsityThreshold = 0.01; // 1% non-zero threshold
    }
    
    public void setAmplitude(int index, Complex amplitude) {
        if (isZero(amplitude)) {
            removeAmplitude(index);
        } else {
            addAmplitude(index, amplitude);
        }
    }
    
    public Complex getAmplitude(int index) {
        for (int i = 0; i < size; i++) {
            if (indices[i] == index) {
                return amplitudes[i];
            }
        }
        return Complex.ZERO;
    }
    
    public void applyHadamard(int targetQubit) {
        int targetMask = 1 << targetQubit;
        Complex invSqrt2 = new Complex(1.0f / (float)Math.sqrt(2), 0);
        
        // Create a map to track processed pairs and accumulate results
        java.util.Map<Integer, Complex> resultMap = new java.util.HashMap<>();
        
        // Process each existing amplitude exactly once
        for (int i = 0; i < size; i++) {
            int index1 = indices[i];
            int index2 = index1 ^ targetMask;
            Complex amp1 = amplitudes[i];
            
            // Only process each pair once (handle the smaller index)
            if (index1 < index2) {
                Complex amp2 = getAmplitude(index2);
                
                // H|0⟩ = (|0⟩ + |1⟩)/√2, H|1⟩ = (|0⟩ - |1⟩)/√2
                Complex newAmp1 = invSqrt2.times(amp1.plus(amp2));
                Complex newAmp2 = invSqrt2.times(amp1.minus(amp2));
                
                // Accumulate results
                accumulateAmplitude(resultMap, index1, newAmp1);
                accumulateAmplitude(resultMap, index2, newAmp2);
            } else if (index2 < index1) {
                // This pair was already processed when we encountered index2
                continue;
            } else {
                // index1 == index2, this shouldn't happen for Hadamard but handle it
                Complex newAmp = invSqrt2.times(amp1);
                accumulateAmplitude(resultMap, index1, newAmp);
            }
        }
        
        // Convert map back to arrays
        convertFromMap(resultMap);
    }
    
    private void accumulateAmplitude(java.util.Map<Integer, Complex> map, int index, Complex amplitude) {
        if (!isZero(amplitude)) {
            map.merge(index, amplitude, Complex::plus);
        }
    }
    
    private void convertFromMap(java.util.Map<Integer, Complex> map) {
        int newSize = map.size();
        if (newSize == 0) {
            // Empty state
            amplitudes = new Complex[1];
            indices = new int[1];
            size = 0;
            return;
        }
        
        // Check capacity and resize if needed
        if (newSize > amplitudes.length) {
            int newCapacity = Math.min(newSize * 2, 50000);
            amplitudes = new Complex[newCapacity];
            indices = new int[newCapacity];
        }
        
        // Copy data from map
        int pos = 0;
        for (java.util.Map.Entry<Integer, Complex> entry : map.entrySet()) {
            amplitudes[pos] = entry.getValue();
            indices[pos] = entry.getKey();
            pos++;
        }
        size = newSize;
    }
    
    public void applyCNOT(int controlQubit, int targetQubit) {
        int controlMask = 1 << controlQubit;
        int targetMask = 1 << targetQubit;
        
        // CNOT only permutes existing amplitudes
        for (int i = 0; i < size; i++) {
            int index = indices[i];
            if ((index & controlMask) != 0) {
                int newIndex = index ^ targetMask;
                indices[i] = newIndex;
            }
        }
    }
    
    public void applyRotationX(int targetQubit, float angle) {
        int targetMask = 1 << targetQubit;
        float cos = (float)Math.cos(angle / 2);
        float sin = (float)Math.sin(angle / 2);
        
        // Create a map to track processed pairs and accumulate results
        java.util.Map<Integer, Complex> resultMap = new java.util.HashMap<>();
        
        // Process each existing amplitude exactly once
        for (int i = 0; i < size; i++) {
            int index1 = indices[i];
            int index2 = index1 ^ targetMask;
            Complex amp1 = amplitudes[i];
            
            // Only process each pair once (handle the smaller index)
            if (index1 < index2) {
                Complex amp2 = getAmplitude(index2);
                
                // Rx = [[cos, -i*sin], [-i*sin, cos]]
                Complex newAmp1 = new Complex(cos * amp1.re() - sin * amp2.im(), 
                                           cos * amp1.im() + sin * amp2.re());
                Complex newAmp2 = new Complex(cos * amp2.re() - sin * amp1.im(), 
                                           cos * amp2.im() + sin * amp1.re());
                
                // Accumulate results
                accumulateAmplitude(resultMap, index1, newAmp1);
                accumulateAmplitude(resultMap, index2, newAmp2);
            } else if (index2 < index1) {
                // This pair was already processed when we encountered index2
                continue;
            } else {
                // index1 == index2, this shouldn't happen for rotation but handle it
                Complex newAmp = new Complex(cos * amp1.re(), cos * amp1.im());
                accumulateAmplitude(resultMap, index1, newAmp);
            }
        }
        
        // Convert map back to arrays
        convertFromMap(resultMap);
    }
    
    public void applyRotationY(int targetQubit, float angle) {
        int targetMask = 1 << targetQubit;
        float cos = (float)Math.cos(angle / 2);
        float sin = (float)Math.sin(angle / 2);
        
        java.util.Map<Integer, Complex> resultMap = new java.util.HashMap<>();
        
        for (int i = 0; i < size; i++) {
            int index1 = indices[i];
            int index2 = index1 ^ targetMask;
            Complex amp1 = amplitudes[i];
            
            if (index1 < index2) {
                Complex amp2 = getAmplitude(index2);
                
                // Ry = [[cos, -sin], [sin, cos]]
                // newAmp1 (bit 0) = cos*amp1 - sin*amp2
                // newAmp2 (bit 1) = sin*amp1 + cos*amp2
                
                Complex newAmp1 = amp1.times(cos).minus(amp2.times(sin));
                Complex newAmp2 = amp1.times(sin).plus(amp2.times(cos));
                
                accumulateAmplitude(resultMap, index1, newAmp1);
                accumulateAmplitude(resultMap, index2, newAmp2);
            } else if (index2 < index1) {
                continue;
            } else {
                // Should not happen
                Complex newAmp = amp1.times(cos);
                accumulateAmplitude(resultMap, index1, newAmp);
            }
        }
        convertFromMap(resultMap);
    }
    
    public void applyRotationZ(int targetQubit, float angle) {
        int targetMask = 1 << targetQubit;
        float cos = (float)Math.cos(angle / 2);
        float sin = (float)Math.sin(angle / 2);
        
        // e^{-i*theta/2} = cos - i*sin
        Complex phase0 = new Complex(cos, -sin);
        // e^{i*theta/2} = cos + i*sin
        Complex phase1 = new Complex(cos, sin);
        
        for (int i = 0; i < size; i++) {
            int index = indices[i];
            if ((index & targetMask) == 0) {
                amplitudes[i] = amplitudes[i].times(phase0);
            } else {
                amplitudes[i] = amplitudes[i].times(phase1);
            }
        }
    }
    
    public float[] getProbabilities() {
        // For very large states, return only non-zero probabilities to avoid OOM
        if (stateSize > 1 << 28) { // 2^28 = 268M elements
            return getNonZeroProbabilities();
        }
        
        float[] probabilities = new float[stateSize];
        
        for (int i = 0; i < size; i++) {
            int index = indices[i];
            Complex amplitude = amplitudes[i];
            probabilities[index] = amplitude.magnitudeSquared();
        }
        
        return probabilities;
    }
    
    private float[] getNonZeroProbabilities() {
        // Return array of [index, probability] pairs for non-zero elements
        float[] result = new float[size * 2];
        for (int i = 0; i < size; i++) {
            result[2*i] = indices[i];
            result[2*i + 1] = amplitudes[i].magnitudeSquared();
        }
        return result;
    }
    
    public long getMemoryUsage() {
        return amplitudes.length * 32 + indices.length * 4; // Complex objects + int indices
    }
    
    private void addAmplitude(int index, Complex amplitude) {
        // Check if amplitude already exists
        for (int i = 0; i < size; i++) {
            if (indices[i] == index) {
                amplitudes[i] = amplitude;
                return;
            }
        }
        
        // Add new amplitude
        if (size < amplitudes.length) {
            amplitudes[size] = amplitude;
            indices[size] = index;
            size++;
        }
    }
    
    private void removeAmplitude(int index) {
        for (int i = 0; i < size; i++) {
            if (indices[i] == index) {
                // Remove by shifting
                for (int j = i; j < size - 1; j++) {
                    amplitudes[j] = amplitudes[j + 1];
                    indices[j] = indices[j + 1];
                }
                size--;
                return;
            }
        }
    }
    
    private void addSparseEntry(Complex[] amps, int[] inds, int pos, int index, Complex amplitude) {
        // Check if already exists
        for (int i = 0; i < pos; i++) {
            if (inds[i] == index) {
                amps[i] = amps[i].plus(amplitude);
                return;
            }
        }
        
        // Add new entry
        if (pos < amps.length) {
            amps[pos] = amplitude;
            inds[pos] = index;
        }
    }
    
    private boolean isZero(Complex c) {
        return Math.abs(c.re()) < 1e-12 && Math.abs(c.im()) < 1e-12;
    }
    
    /**
     * Reset the sparse state to |0...0⟩ basis state
     * Used for state vector pooling in optimized shot execution
     */
    public void resetToZero() {
        // Clear all existing amplitudes
        size = 0;
        
        // Set |0...0⟩ state (index 0 = 1, all others = 0)
        if (amplitudes.length > 0) {
            amplitudes[0] = Complex.ONE;
            indices[0] = 0;
            size = 1;
        }
    }
}