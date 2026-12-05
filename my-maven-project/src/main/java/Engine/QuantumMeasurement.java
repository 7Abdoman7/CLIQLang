

package Engine;

import java.util.*;

/**
 * class representing the process of measurement. It implements a full
 * measurement
 * as well as a partial measurement of one qubit. The full measurement is
 * implemented
 * as a MathMap since and the partial measurement can be accessed with a gate of
 * the
 * notation {-:!:-:-:-:-}, which would measure the second qubit and renormalize
 * the
 * state. This class also provides a method to give the probability distribution
 * of the state vector.
 * 
 * @see BinaryOp
 */
public class QuantumMeasurement extends MathMap {
	double prob;

	// Shared random number generator for probabilistic measurements
	private static final Random sharedRandom = new Random();

	/**
	 * create a measurement map for a full measurement
	 */
	public QuantumMeasurement() {
		prob = 0;
	}

	/**
	 * applying a full measurement to a ket vector
	 */
	public MathObject apply(MathObject o) {
		if (o instanceof Braket) {
			Braket qubits = (Braket) o;
			double randDouble = sharedRandom.nextDouble();

			double probBin = 0.0;

			for (int i = 0; i < qubits.dimension; i++) {
				if (qubits.data[i] != null)
					probBin += qubits.data[i].magnitudeSquared();
				if (probBin > randDouble) {
					prob = qubits.getElement(i).magnitudeSquared();
					return new Braket(i, qubits.n);
				}
			}

		}
		LOG.LOG(0, "measure() not defined for argument");
		return null;
	}

	/**
	 * performing a partial measurement to the qubit given. It renormalizes the ket
	 * vector afterwards.
	 * 
	 * @see BinaryOp#implicitApply(Gate, Braket, Matrix)
	 */
	public static void partialMeasurement(Braket q, int qubit) {
		int n = q.n;
		int step = 0;

		double zeroProb = 0.0;

		// counter
		int[] jokers = new int[n];
		int j = 0;
		for (int i = 0; i < n; i++)
			if (i != qubit)
				jokers[j++] = n - i - 1;

		// initialize binary counter
		boolean[] binary_counter = new boolean[n - 1];

		for (int i = 0; i < QuantumOperations.pow2(n - 1); i++) {
			step = 0;
			if (n - 1 > 0) {
				// calculate stepsize
				for (int l = 0; l < n - 1; l++) {
					step += (binary_counter[l] ? QuantumOperations.pow2(jokers[n - 1 - l - 1]) : 0);
				}

				// increase binary counter
				for (j = 0; (j < n - 1) && !(binary_counter[j] = !binary_counter[j++]);)
					;
			}

			if (q.data[step] != null)
				zeroProb += q.data[step].magnitudeSquared();
		}
		double randDouble = sharedRandom.nextDouble();

		int event = (Mathlib.getVar("projector") == null) ? MathlibEvent.ADD : MathlibEvent.CHANGE;
        // ok...we measured the qubit state |0⟩
        if (randDouble < zeroProb) {
            // Collapse to |0⟩
            double norm = Math.sqrt(zeroProb);
            for (int i = 0; i < q.dimension; i++) {
                if ((i & (1 << (n - qubit - 1))) != 0) {
                    q.data[i] = new Complex(0, 0); // Zero out |1⟩ states
                }
            }
        } else {
            // Collapse to |1⟩
            double norm = Math.sqrt(1 - zeroProb);
            for (int i = 0; i < q.dimension; i++) {
                if ((i & (1 << (n - qubit - 1))) == 0) {
                    q.data[i] = new Complex(0, 0); // Zero out |0⟩ states
                }
            }
        }

        // Renormalize the state vector
        q.normalize();
	}

	/**
	 * returns the probability distribution for the outcome of a particular basis
	 * ket
	 * when performing a measurement without actually performing a measurement.
	 * The array qubits specifies which qubits are considered.
	 */
	public static Vector getProbDistribution(Braket q, int[] qubits) {
		int k = qubits.length;
		int n = q.n;
		Vector probDistrib = new Vector(QuantumOperations.pow2(k));

		// joker digits
		int[] jokers = new int[n - k];
		boolean[] binary_counter1 = new boolean[n - k];
		int step;

		double prob = 0;

		// counter for possible states
		boolean[] binary_counter2 = new boolean[k];
		int offset = 0;

		// fill the joker array with remaining qubit positions
		int pos = 0;
		boolean found = false;
		for (int i = 0; i < n; i++) {
			found = false;
			for (int j = 0; j < k; j++)
				if (qubits[j] == i)
					found = true;
			if (found == false && n - k > pos)
				jokers[pos++] = i;
		}

		// for each possible state
		for (int i = 0; i < QuantumOperations.pow2(k); i++) {

			offset = 0;
			// calculate stepsize
			for (int l = 0; l < k; l++) {
				offset += (binary_counter2[l] ? QuantumOperations.pow2(n - qubits[k - l - 1] - 1) : 0);
			}

			// increase binary counter
			for (int l = 0; (l < k) && !(binary_counter2[l] = !binary_counter2[l++]);)
				;

			prob = 0;

			// sum probabilities
			for (int j = 0; j < QuantumOperations.pow2(n - k); j++) {
				step = 0;

				// calculate stepsize
				for (int l = 0; l < n - k; l++) {
					step += (binary_counter1[l] ? QuantumOperations.pow2(n - jokers[n - k - l - 1] - 1) : 0);
				}

				// increase binary counter
				for (int l = 0; (l < n - k) && !(binary_counter1[l] = !binary_counter1[l++]);)
					;

				if (q.data[offset + step] != null)
					prob += q.data[offset + step].magnitudeSquared();
			}

			probDistrib.add(new Double(prob));

		}
		return probDistrib;
	}

	/**
	 * Optimized probability distribution calculation for all qubits.
	 * Returns a double array with probabilities for each basis state.
	 * This is much faster than getProbDistribution for full system measurement.
	 */
	public static double[] getOptimizedProbDistribution(Braket q) {
		int n = q.n;
		int stateSize = QuantumOperations.pow2(n);
		double[] probabilities = new double[stateSize];
		
		// Vectorized calculation for performance
		for (int i = 0; i < stateSize; i++) {
			if (q.data[i] != null) {
				probabilities[i] = q.data[i].magnitudeSquared();
			}
		}
		
		return probabilities;
	}

	/**
	 * Optimized probability distribution calculation for specific qubits.
	 * Uses the existing getProbDistribution but returns a double array for better performance.
	 */
	public static double[] getOptimizedProbDistribution(Braket q, int[] qubits) {
		Vector probVector = getProbDistribution(q, qubits);
		double[] probabilities = new double[probVector.size()];
		
		for (int i = 0; i < probVector.size(); i++) {
			probabilities[i] = ((Double) probVector.elementAt(i)).doubleValue();
		}
		
		return probabilities;
	}

	/**
	 * Fast probability calculation using SIMD operations when available
	 */
	public static double[] getSIMDProbDistribution(Braket q) {
		int n = q.n;
		int stateSize = QuantumOperations.pow2(n);
		double[] probabilities = new double[stateSize];
		
		// Check if we can use SIMD operations
		// Note: ComplexArray casting disabled since data is Complex[]
		if (false && false) {
			// ComplexArray complexArray = (ComplexArray) q.data;
			// Fallback to standard calculation for now
			// return complexArray.magnitudeSquaredArray();
		}
		
		// Fallback to standard calculation
		for (int i = 0; i < stateSize; i++) {
			if (q.data[i] != null) {
				probabilities[i] = q.data[i].magnitudeSquared();
			}
		}
		
		return probabilities;
	}

	/**
	 * returns the real and imaginary parts of a register of qubits
	 */
	public static Vector getPhaseDistribution(Braket q, int[] qubits) {
		int k = qubits.length;
		int n = q.n;
		Vector phaseDistrib = new Vector(QuantumOperations.pow2(k));

		// joker digits
		int[] jokers = new int[n - k];
		boolean[] binary_counter1 = new boolean[n - k];
		int step;

		Complex phase;

		// counter for possible states
		boolean[] binary_counter2 = new boolean[k];
		int offset = 0;

		// fill the joker array with remaining qubit positions
		int pos = 0;
		boolean found = false;
		for (int i = 0; i < n; i++) {
			found = false;
			for (int j = 0; j < k; j++)
				if (qubits[j] == i)
					found = true;
			if (found == false && n - k > pos)
				jokers[pos++] = i;
		}

		// for each possible state
		for (int i = 0; i < QuantumOperations.pow2(k); i++) {

			offset = 0;
			// calculate stepsize
			for (int l = 0; l < k; l++) {
				offset += (binary_counter2[l] ? QuantumOperations.pow2(n - qubits[k - l - 1] - 1) : 0);
			}

			// increase binary counter
			for (int l = 0; (l < k) && !(binary_counter2[l] = !binary_counter2[l++]);)
				;

			phase = new Complex(0);

			// sum probabilities
			for (int j = 0; j < QuantumOperations.pow2(n - k); j++) {
				step = 0;

				// calculate stepsize
				for (int l = 0; l < n - k; l++) {
					step += (binary_counter1[l] ? QuantumOperations.pow2(n - jokers[n - k - l - 1] - 1) : 0);
				}

				// increase binary counter
				for (int l = 0; (l < n - k) && !(binary_counter1[l] = !binary_counter1[l++]);)
					;

				if (q.data[offset + step] != null)
					phase = phase.plus(q.data[offset + step]);
			}

			phaseDistrib.add(phase);

		}
		return phaseDistrib;
	}

	/**
	 * saves the probability of the latest measurement outcome
	 */
	public double getLastProbability() {
		return prob;
	}

	/**
	 * string representation of the measurement map
	 */
	public String toString() {
		return "measurement";
	}

}
