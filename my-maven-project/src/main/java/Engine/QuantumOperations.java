

package Engine;

/**
 * <p>
 * This class represents a binary operator of the form '+', '-', '*' or '/'.
 * It has all the specialized routines for different arguments build in. For
 * fast
 * quantum simulations it has static functions specialized in applying gates to
 * qubits given as ket vectors. In contrast to the normal operations, the
 * specialized gate methods do not copy the argument, but the result
 * is written into the argument object.
 * </p>
 * The binary operator is identified by the <tt>Tokenizer</tt> class and
 * executed
 * by the <tt>Parse</tt> class.
 * 
 * @see Tokenizer
 * @see Parse
 * @see Braket
 */
public class QuantumOperations extends Operator {
	/**
	 * identifies the operator
	 */
	protected char data;

	/**
	 * creates a binary operator according to the char given. Valid input values:
	 * +,-,*,\
	 */
	public QuantumOperations(char c) {
		data = c;
	}

	/**
	 * this is the generic apply method. It dispatches the computation request
	 * according
	 * to the type of the given arguments. Usually, the compiler is able to bind
	 * type specific methods at compile time, but since at compile time it is not
	 * clear, which argument type <tt>Parse</tt> might parse, this cannot be done.
	 * 
	 * @param s1 left hand side argument
	 * @param s2 right hand side argument
	 * @return resulting MathObject
	 */
	public MathObject apply(MathObject s1, MathObject s2) {
		MathObject result = null;

		if ((s1 instanceof Complex) && (s2 instanceof Complex)) {
			result = apply((Complex) s1, (Complex) s2);
		} else if ((s1 instanceof Complex) && (s2 instanceof Vect)) {
			result = apply((Complex) s1, (Vect) s2);
		} else if ((s2 instanceof Complex) && (s1 instanceof Vect)) {
			result = apply((Complex) s2, (Vect) s1);
		} else if ((s1 instanceof Vect) && (s2 instanceof Vect)) {
			result = apply((Vect) s1, (Vect) s2);
		} else if ((s1 instanceof Complex) && (s2 instanceof Matrix)) {
			result = apply((Complex) s1, (Matrix) s2);
		} else if ((s1 instanceof Matrix) && (s2 instanceof Complex)) {
			result = apply((Matrix) s1, (Complex) s2);
		} else if ((s1 instanceof Matrix) && (s2 instanceof Matrix)) {
			result = apply((Matrix) s1, (Matrix) s2);
		} else if ((s1 instanceof Matrix) && (s2 instanceof Vect)) {
			result = apply((Matrix) s1, (Vect) s2);
		} else if ((s1 instanceof Gate) && (s2 instanceof Vect)) {
			result = apply((Gate) s1, (Vect) s2);
		}
		if (result == null) {
		}
		return result;
	}

	/**
	 * Complex-Complex operations (+,-,*,/)
	 */
	public MathObject apply(Complex s1, Complex s2) {
		if (data == '+') {
			return s1.plus(s2);
		} else if (data == '-') {
			return s1.minus(s2);
		} else if (data == '*') {
			return s1.times(s2);
		} else if (data == '/') {
			return s1.divided(s2);
		} else {
			return null;
		}
	}

	/**
	 * Complex-Vector operations (*)
	 */
	public MathObject apply(Complex s1, Vect v2) {
		Vect result;
		switch (data) {
			case '*': {
				if (s1.magnitude() == 0)
					return new Complex(0);
				if (v2 instanceof Braket)
					result = new Braket(((Braket) v2));
				else
					result = new Vect((Vect) v2);

				if (v2 instanceof Braket && ((Braket) v2).isBra())
					s1.conjugate();
				for (int i = 0; i < v2.dimension; i++) {
					result.data[i] = v2.getElement(i).times(s1);
				}
				if (v2 instanceof Braket && ((Braket) v2).isBra())
					s1.conjugate();
				return result;
			}
			case '+':
			case '-': {
				if (s1.magnitude() == 0)
					return v2;
				else
					return null;
			}
			default:
				return null;
		}
	}

	/**
	 * Vector-Vector operation (+,-,*,#)
	 */
	public MathObject apply(Vect v1, Vect v2) {
		switch (data) {
			case '+': {
				Vect result = null;
				if ((v1.dimension == v2.dimension) && (v1.transpose == v2.transpose)) {
					if ((v2 instanceof Braket) || (v1 instanceof Braket)) {
						assert v2 instanceof Braket;
						result = new Braket(((Braket) v2).n);
					} else
						result = new Vect(v1.dimension);
					for (int i = 0; i < v1.dimension; i++) {
						result.data[i] = v1.getElement(i).plus(v2.getElement(i));
					}
					if (v1.transpose)
						if (!(result instanceof Braket))
							result.transpose();
					return result;
				} else
					return null;
			}
			case '-': {
				Vect result = null;
				if ((v1.dimension == v2.dimension) && (v1.transpose == v2.transpose)) {
					if ((v2 instanceof Braket) || (v1 instanceof Braket)) {
						assert v2 instanceof Braket;
						result = new Braket(((Braket) v2).n);
					} else
						result = new Vect(v1.dimension);

					for (int i = 0; i < v1.dimension; i++) {
						result.data[i] = v1.getElement(i).minus(v2.getElement(i));
					}
					if (v1.transpose)
						if (!(result instanceof Braket))
							result.transpose();

					return result;
				} else
					return null;
			}

			// inner product
			case '*': {
				if (v1.dimension == v2.dimension) {
					Complex result = new Complex();
					for (int i = 0; i < v2.dimension; i++) {
						result = result.plus(v1.getElement(i).times(v2.getElement(i)));
					}
					return new Complex(result);
				} else
					return null;
			}
			// outer product
			case '#': {
				if ((v1.transpose) && (!v2.transpose)) {
					Matrix result = new Matrix(v1.dimension, v2.dimension);
					for (int i = 0; i < v1.dimension; i++) {
						for (int j = 0; j < v2.dimension; j++) {
							result.getData()[i][j] = v1.getElement(i).times(v2.getElement(j));
						}
					}
					return result;
				} else if ((v1.transpose) && (v2.transpose)) {
					Vect result = new Vect(v1.dimension * v2.dimension);
					result.transpose();
					try {
						if ((v2 instanceof Braket) && (v1 instanceof Braket))
							result = Braket.parseBraket(result);
					} catch (Exception e) {
						LOG.LOG(0, e.getMessage());
						return null;
					}

					for (int i = 0; i < v1.dimension; i++) {
						for (int j = 0; j < v2.dimension; j++) {
							result.data[i * v2.dimension + j] = v1.getElement(i).times(v2.getElement(j));
						}
					}
					return result;
				} else if ((v1.transpose == false) && (v2.transpose == true)) {
					Matrix result = new Matrix(v2.dimension, v1.dimension);
					for (int i = 0; i < v1.dimension; i++) {
						for (int j = 0; j < v2.dimension; j++) {
							result.getData()[j][i] = v1.getElement(i).times(v2.getElement(j));
						}
					}
					return result;
				} else if ((v1.transpose == false) && (v2.transpose == false)) {
					Vect result = new Vect(v1.dimension * v2.dimension);

					try {
						if ((v2 instanceof Braket) && (v1 instanceof Braket))
							result = Braket.parseBraket(result);
					} catch (Exception e) {
						LOG.LOG(0, e.getMessage());
						return null;
					}

					for (int i = 0; i < v1.dimension; i++) {
						for (int j = 0; j < v2.dimension; j++) {
							result.data[i * v2.dimension + j] = v1.getElement(i).times(v2.getElement(j));
						}
					}
					return result;

				}
				return null;
			}
		}
		return null;
	}

	/**
	 * matrix-matrix operations (+,-,*,#)
	 */
	public MathObject apply(Matrix m1, Matrix m2) {
		Matrix result = null;
		switch (data) {
			case '+': {
				if ((m1.n() == m2.n()) && (m1.m() == m2.m())) {

					result = new Matrix(m1.n(), m1.m());
					for (int i = 0; i < m1.n(); i++) {
						for (int j = 0; j < m1.m(); j++) {
							result.setElement(i, j, m1.getElement(i, j).plus(m2.getElement(i, j)));
						}
					}
				}
				return result;
			}
			case '-': {
				if ((m1.n() == m2.n()) && (m1.m() == m2.m())) {
					result = new Matrix(m1.n(), m1.m());
					for (int i = 0; i < m1.n(); i++) {
						for (int j = 0; j < m1.m(); j++) {
							result.setElement(i, j, m1.getElement(i, j).minus(m2.getElement(i, j)));
						}
					}
				}
				return result;
			}
			case '*': {
				if ((m1.m() == m2.n()) && (m1.n() == m2.m())) {

					result = new Matrix(m1.n(), m2.m());
					for (int i = 0; i < m1.n(); i++) {
						for (int j = 0; j < m2.m(); j++) {
							for (int u = 0; u < m1.m(); u++) {
								result.setElement(i, j,
										result.getElement(i, j).plus(m1.getElement(i, u).times(m2.getElement(u, j))));
							}
						}
					}
				}
				return result;
			}
			// outer product
			case '#': {
				result = new Matrix(m1.n() * m2.n(), m1.m() * m2.m());
				for (int i1 = 0; i1 < m1.n(); i1++) {
					for (int j1 = 0; j1 < m1.m(); j1++) {
						for (int i2 = 0; i2 < m2.n(); i2++) {
							for (int j2 = 0; j2 < m2.m(); j2++) {
								result.setElement(i1 * m2.n() + i2, j1 * m2.m() + j2,
										m1.getElement(i1, j1).times(m2.getElement(i2, j2)));
							}
						}
					}
				}
				return result;
			}
		}
		return null;
	}

	/**
	 * complex-matrix operations (*)
	 */
	public MathObject apply(Complex s1, Matrix m2) {
		Matrix result = null;
		switch (data) {
			case '*': {
				// CPU implementation
				result = new Matrix(m2.n(), m2.m());
				for (int i = 0; i < m2.n(); i++) {
					for (int j = 0; j < m2.m(); j++) {
						result.setElement(i, j, m2.getElement(i, j).times(s1));
					}
				}
				return result;
			}
			case '+':
			case '-': {
				if (s1.magnitude() == 0)
					return m2;
				else
					return null;
			}
		}
		return null;
	}

	/**
	 * matrix-complex operations (*,/)
	 */
	public MathObject apply(Matrix m1, Complex s2) {
		Matrix result = null;
		switch (data) {
			case '*': {
				// CPU implementation
				result = new Matrix(m1.n(), m1.m());
				for (int i = 0; i < m1.n(); i++) {
					for (int j = 0; j < m1.m(); j++) {
						result.setElement(i, j, m1.getElement(i, j).times(s2));
					}
				}
				return result;
			}
			case '/': {
				result = new Matrix(m1.n(), m1.m());
				for (int i = 0; i < m1.n(); i++) {
					for (int j = 0; j < m1.m(); j++) {
						result.setElement(i, j, m1.getElement(i, j).divided(s2));
					}
				}
				return result;
			}
			case '+':
			case '-': {
				if (s2.magnitude() == 0)
					return m1;
				else
					return null;
			}
		}
		return null;
	}

	/**
	 * matrix-vector operations (*)
	 */
	public MathObject apply(Matrix m1, Vect v2) {
		Vect result = null;
		switch (data) {
			case '*': {
				if ((m1.m() == v2.dimension) && (v2.transpose)) {
					if ((v2 instanceof Braket) && (m1.n() == m1.m()))
						result = new Braket(((Braket) v2).n);
					else
						result = new Vect(m1.n());

					for (int i = 0; i < m1.n(); i++) {
						for (int u = 0; u < m1.m(); u++) {
							result.data[i] = result.getElement(i).plus(m1.getElement(i, u).times(v2.getElement(u)));
						}
					}
					if (!(result instanceof Braket))
						result.transpose();
					return result;
				}
			}
		}
		return null;
	}

	public static int pow2(int exp) {
		return 1 << exp;
	}

	/**
	 * gate-vector operations (*)
	 */
	public MathObject apply(Gate g1, Vect v2) {
		Braket result = new Braket(g1.n);
		implicitApply(g1, (Braket)v2, null);
		// This method now serves as a wrapper. The actual logic is in implicitApply.
		// The original logic was complex and has been replaced by optimized kernels.
		// The return value should be the modified vector v2.
		return v2;
	}

	/**
	 * Optimized Gate Application Dispatcher.
	 * This method analyzes the gate and calls the most efficient kernel to apply it.
	 *
	 * @param gate The quantum gate to apply.
	 * @param state The quantum state (ket vector) to modify.
	 * @param error An optional 2x2 matrix for simulating operational errors.
	 */
	public static void implicitApply(Gate gate, Braket state, Matrix error) {
		if (pow2(gate.n) != state.dimension) {
			LOG.LOG(0, "Error: Gate qubit count (" + gate.n + ") does not match Braket dimension (" + state.dimension + ")");
			return;
		}

		Mathlib.fireComputationEvent(gate, state, 0, 0, ComputationEvent.STARTED);

		String descr = gate.getGateDescription();
		int n = gate.n;
		int[] controls = new int[n];
		int[] targets = new int[n];
		int numControls = 0;
		int numTargets = 0;

		for (int i = 0; i < n; i++) {
			char c = descr.charAt(i);
			if (c == '1') {
				controls[numControls++] = i;
			} else if (c == 'm') {
				targets[numTargets++] = i;
			} else if (c == '!') {
				QuantumMeasurement.partialMeasurement(state, i);
				// After measurement, no other gate logic should be applied for this operation
				Mathlib.fireComputationEvent(gate, state, 0, 0, ComputationEvent.DONE);
				return; 
			}
		}

		// --- Dispatch to optimized kernels ---
		if (numTargets == 1) {
			// If an error matrix is provided (e.g., to model imperfect fidelity), compose it first.
			Matrix gateMatrix = gate.getMatrix();
			if (error != null) { try { gateMatrix = error.multiply(gateMatrix); } catch (Throwable t) { } }
			// Diagonal fast-path
			if (gateMatrix != null && gateMatrix.n() == 2 && gateMatrix.m() == 2 && gateMatrix.isDiagonal()) {
				applySingleQubitDiagonal(state, gateMatrix, targets[0], controls, numControls);
			} else {
				applySingleQubitGate(state, gateMatrix, targets[0], controls, numControls);
			}
		} else if (numTargets == 2 && numControls == 0 && "SWAP".equalsIgnoreCase(gate.getMatrixName())) {
			applySwapGate(state, targets[0], targets[1]);
		} else if (numTargets > 1) {
			// Fallback to general NxN for multi-target gates (e.g., custom 4x4 matrix)
			implicitApplyNxN(gate, state);
		}

		Mathlib.fireComputationEvent(gate, state, 0, 0, ComputationEvent.DONE);
	}

	/**
	 * Optimized kernel for applying a single-qubit gate, potentially controlled.
	 *
	 * @param state The quantum state to modify.
	 * @param matrix The 2x2 unitary matrix of the gate.
	 * @param targetQubit The index of the target qubit.
	 * @param controls An array of control qubit indices.
	 * @param numControls The number of control qubits.
	 */
	private static void applySingleQubitGate(Braket state, Matrix matrix, int targetQubit, int[] controls, int numControls) {
		int n = state.n;
		int targetBit = 1 << (n - 1 - targetQubit);
		int controlMask = 0;
		for (int i = 0; i < numControls; i++) {
			controlMask |= (1 << (n - 1 - controls[i]));
		}
		Complex m00 = matrix.getElement(0, 0);
		Complex m01 = matrix.getElement(0, 1);
		Complex m10 = matrix.getElement(1, 0);
		Complex m11 = matrix.getElement(1, 1);
		for (int i = 0; i < state.dimension; i++) {
			if ((i & targetBit) == 0) {
				if ((i & controlMask) == controlMask) {
					int i0 = i;
					int i1 = i | targetBit;
					Complex c0 = state.getElement(i0);
					Complex c1 = state.getElement(i1);
					Complex t0 = m00.times(c0).plus(m01.times(c1));
					Complex t1 = m10.times(c0).plus(m11.times(c1));
					state.data[i0] = t0;
					state.data[i1] = t1;
				}
			}
		}
	}

	/**
	 * Public helper for applying a 2x2 single-qubit matrix with optional controls.
	 */
	public static void applySingleQubitMatrix(Braket state, Matrix matrix, int targetQubit, int[] controls, int numControls) {
		if (matrix != null && matrix.n() == 2 && matrix.m() == 2 && matrix.isDiagonal()) {
			applySingleQubitDiagonal(state, matrix, targetQubit, controls, numControls);
		} else {
			applySingleQubitGate(state, matrix, targetQubit, controls, numControls);
		}
	}

	/**
	 * Optimized kernel for applying a diagonal single-qubit gate diag(d00, d11).
	 */
	private static void applySingleQubitDiagonal(Braket state, Matrix matrix, int targetQubit, int[] controls, int numControls) {
		int n = state.n;
		int targetBit = 1 << (n - 1 - targetQubit);
		int controlMask = 0;
		for (int i = 0; i < numControls; i++) {
			controlMask |= (1 << (n - 1 - controls[i]));
		}
		Complex d00 = matrix.getElement(0, 0);
		Complex d11 = matrix.getElement(1, 1);
		for (int i = 0; i < state.dimension; i++) {
			if ((i & controlMask) == controlMask) {
				if ((i & targetBit) == 0) {
					Complex c0 = state.getElement(i);
					if (c0 != null) state.data[i] = d00.times(c0);
				} else {
					Complex c1 = state.getElement(i);
					if (c1 != null) state.data[i] = d11.times(c1);
				}
			}
		}
	}

	/**
	 * Optimized kernel for applying a SWAP gate.
	 *
	 * @param state The quantum state to modify.
	 * @param qubit1 The index of the first qubit.
	 * @param qubit2 The index of the second qubit.
	 */
	private static void applySwapGate(Braket state, int qubit1, int qubit2) {
		int n = state.n;
		int bit1 = 1 << (n - 1 - qubit1);
		int bit2 = 1 << (n - 1 - qubit2);

		for (int i = 0; i < state.dimension; i++) {
			// Find states where the two qubits differ, e.g., |...0...1...>
			// The condition (i & bit1) == 0 ensures we only perform the swap once per pair.
			if (((i & bit1) == 0) && ((i & bit2) != 0)) {
				// Construct the index of the state to swap with, e.g., |...1...0...>
				int j = (i & ~bit2) | bit1; 

				// Swap the amplitudes
				Complex temp = state.data[i];
				state.data[i] = state.data[j];
				state.data[j] = temp;
			}
		}
	}


	/**
	 * this method applies a general unitary NxN matrix onto the corresponding
	 * subspace as specified by the Gate argument to the ket given by v2.
	 * N = 2^ms, where ms is the number of 'm' characters in the gate description.
	 *
	 * @see QuantumOperations#implicitApply(Gate, Braket, Matrix)
	 */
	public static void implicitApplyNxN(Gate g1, Braket v2) {
		int n = g1.n;
		if (pow2(n) != v2.dimension) {
			LOG.LOG(0, "Error: Gate qubit count (" + n + ") does not match Braket dimension (" + v2.dimension + ")");
			return;
		}

		int cs = 0; 
		int ms = 0; 
		int first = 0; 
		int[] m_positions = new int[n]; 
		int[] joker_positions = new int[n]; 
		int joker_count = 0;

		for (int k = 0; k < n; k++) {
			switch (g1.gate_descr.charAt(k)) {
				case '1':
					cs++;
					first += pow2(n - k - 1);
					break;
				case 'm':
					m_positions[ms] = n - k - 1; 
					ms++;
					break;
				case '-':
					joker_positions[joker_count] = n - k - 1; 
					joker_count++;
					break;
				case 'u':
				case 'd':
				case '!':
					LOG.LOG(0, "Error: implicitApplyNxN called for gate type '" + g1.gate_descr.charAt(k)
							+ "'. Use appropriate specific method.");
					return;
			}
		}
        
        // Reverse the order of target mappings so the first target acts as the most-significant bit
        if (ms > 1) {
            for (int a = 0, b = ms - 1; a < b; a++, b--) {
                int tmp = m_positions[a];
                m_positions[a] = m_positions[b];
                m_positions[b] = tmp;
            }
        }
        
		if (ms == 0) return;
		if (ms == 1) {
            // This case should be handled by applySingleQubitGate now.
            // If it ever gets here, it means the dispatcher has a flaw.
            LOG.LOG(0, "Warning: Re-routing single-target gate from implicitApplyNxN to applySingleQubitGate.");
            int targetQubit = -1;
             for(int k=0; k<n; k++) { if(g1.gate_descr.charAt(k) == 'm') { targetQubit = k; break; } }
            applySingleQubitGate(v2, g1.getMatrix(), targetQubit, new int[0], 0); // Assuming no controls if we get here
			return;
		}

		int subSpaceDim = pow2(ms);
		int numJokerStates = pow2(joker_count);
		Matrix matrix = g1.getMatrix();

		if (matrix == null) {
			LOG.LOG(0, "Error: Gate " + g1 + " requires a matrix but none is defined.");
			return;
		}
		if (matrix.n() != subSpaceDim || matrix.m() != subSpaceDim) {
			LOG.LOG(0, "Error: Gate matrix dimensions [" + matrix.n() + "x" + matrix.m()
					+ "] do not match required subspace dimension [" + subSpaceDim + "x" + subSpaceDim + "]");
			return;
		}
		
		int[] subSpaceOffsets = new int[subSpaceDim];
		for (int i = 0; i < subSpaceDim; i++) {
			int offset = 0;
			for(int l=0; l < ms; l++){
				if(((i >> l) & 1) == 1){
					offset |= (1 << m_positions[l]);
				}
			}
			subSpaceOffsets[i] = offset;
		}

		Complex[] currentSubspaceState = new Complex[subSpaceDim];

		for (int i_joker = 0; i_joker < numJokerStates; i_joker++) {
			int step = 0;
			if (joker_count > 0) {
				for (int l = 0; l < joker_count; l++) {
					if (((i_joker >> l) & 1) == 1) {
						step |= (1 << joker_positions[l]);
					}
				}
			}

			// --- Extract the current subspace state ---
			for (int local_idx = 0; local_idx < subSpaceDim; local_idx++) {
				int global_idx = first + subSpaceOffsets[local_idx] + step;
                currentSubspaceState[local_idx] = v2.getElement(global_idx);
			}

			// --- Apply the matrix transformation ---
			if (matrix.isDiagonal()) {
				for (int row = 0; row < subSpaceDim; row++) {
					int global_idx_out = first + subSpaceOffsets[row] + step;
					Complex amp = currentSubspaceState[row];
					if (amp != null) {
						Complex d = matrix.getDiagonalElement(row);
						Complex out = d.times(amp);
						v2.data[global_idx_out] = (out.magnitudeSquared() > Complex.getEpsilon() * Complex.getEpsilon()) ? out : null;
					} else {
						v2.data[global_idx_out] = null;
					}
				}
			} else {
				for (int row = 0; row < subSpaceDim; row++) {
					int global_idx_out = first + subSpaceOffsets[row] + step;
					Complex sum = new Complex(0,0);
					for (int col = 0; col < subSpaceDim; col++) {
						Complex matrixElement = matrix.getElement(row, col);
						Complex oldAmplitude = currentSubspaceState[col];
						if (oldAmplitude.magnitudeSquared() > 0) {
							sum.plusEquals(matrixElement.times(oldAmplitude));
						}
					}
					v2.data[global_idx_out] = (sum.magnitudeSquared() > Complex.getEpsilon() * Complex.getEpsilon()) ? sum : null;
				}
			}
		}
	}
	
	/**
	 * decides whether the current operator precedes the operator given as
	 * a parameter.
	 * 
	 * @param b a binary operator to compare with
	 */
	public boolean precedence(QuantumOperations b) {
		if (("+-".indexOf(this.data) != -1) && ("*#/".indexOf(b.data) != -1))
			return false;
		else
			return true;
	}

	/**
	 * returns the string representation of the binary operator
	 */
	public String toString() {
		return Character.toString(data);
	}
}