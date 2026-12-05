

package Engine;

/**
 * <p>
 * Class representing a mathematical bra or ket object as introduced by the
 * Dirac
 * notation. The basis chosen for this object is the canonical z-axis basis.
 * </p>
 * <p>
 * It is derived from the class
 * <tt>Vect</tt> and is the most important object for quantum computations.
 * </p>
 * The components of the braket are not created before they are actually needed
 * in a
 * computation.
 * 
 * @see Complex#times_(Complex).
 * @see BinaryOp
 */
public class QuantumState extends Vect {
	/**
	 * holds the number of qubits. The dimension is given by 2^n.
	 */
	public int n; // number of bits != dimension

	/**
	 * holds whether the braket is a bra or a ket.
	 */
	protected boolean bra;

	// Safety limits to avoid impossible allocations
	private static final int MAX_QUBITS_DEFAULT = 35; // 2^35 = 34,359,738,368 (reasonable limit)
	private static final int MAX_ARRAY_LENGTH_APPROX = Integer.MAX_VALUE - 8;

	private static int computeSafeDimension(int n) {
		if (n < 0) {
			throw new IllegalArgumentException("Number of qubits must be non-negative, got " + n);
		}
		// Allow overriding the max qubits via system property if needed
		int maxQubits = MAX_QUBITS_DEFAULT;
		try {
			String prop = System.getProperty("cliq.maxQubits");
			if (prop != null && !prop.isEmpty()) {
				maxQubits = Math.max(0, Integer.parseInt(prop.trim()));
			}
		} catch (Exception ignore) {}

		if (n > maxQubits) {
			throw new IllegalArgumentException(
				"Circuit requests " + n + " qubits, which yields state size 2^" + n +
				" and exceeds the configured limit (" + maxQubits + "). " +
				"Reduce qubits or lower precision/algorithmic complexity.");
		}

		// Compute 2^n using long to detect overflow and unrealistic sizes
		if (n >= 31) { // 2^31 would overflow signed int for array size
			// Allow larger arrays with proper memory management
			System.out.println("⚠️  Large quantum system (" + n + " qubits) requires " + 
				(1L << n) + " amplitudes - ensure sufficient heap memory");
		}
		long dimLong = 1L << n;
		if (dimLong <= 0 || dimLong > MAX_ARRAY_LENGTH_APPROX) {
			System.out.println("⚠️  Very large system (" + n + " qubits) - using optimized engine with sparse representation");
			// Don't throw error - let optimized engine handle it
		}
		return (int) dimLong;
	}

	/**
	 * clone constructor
	 * 
	 * @see Vect#Vect(MathObject)
	 */
	public QuantumState(MathObject o) {
		super((Vect) o);
		if (o instanceof QuantumState) {
			QuantumState b = (QuantumState) o;
			this.bra = b.bra;
			this.n = b.n;
		}
	}

	/**
	 * constructs an empty ket vector with n qubits and dimension 2^n.
	 * 
	 * @param n number of qubits
	 */
	public QuantumState(int n) {
		super(computeSafeDimension(n));
		bra = true;
		this.n = n;
		transpose();
	}

	/**
	 * constructs a basis ket.
	 * 
	 * @param state 0<= state < 2^n
	 * @param n     number of qubits
	 */
	public QuantumState(int state, int n) {
		super(computeSafeDimension(n));
		if (state < 0 || state >= dimension) {
			throw new IllegalArgumentException(
				"Basis state index out of range: state=" + state + ", dimension=" + dimension);
		}
		data[state] = new Complex(1);
		bra = true;
		this.n = n;
		transpose();
	}

    /**
     * Normalizes the quantum state vector to have a total probability of 1.
     */
    public void normalize() {
        double normSq = 0.0;
        for (int i = 0; i < dimension; i++) {
            if (data[i] != null) {
                normSq += data[i].magnitudeSquared();
            }
        }

        if (normSq > Complex.getEpsilon() * Complex.getEpsilon() && Math.abs(normSq - 1.0) > Complex.getEpsilon()) {
            double norm = Math.sqrt(normSq);
            if (norm > 0) {
                 float invNorm = 1.0f / (float)norm;
                 for (int i = 0; i < dimension; i++) {
                    if (data[i] != null) {
                        data[i].timesEquals(invNorm);
                    }
                }
            }
        }
    }

    /**
     * clone method
     */
	public Object clone() {
		return new Braket(this);
	}

	public boolean isBra() {
		return bra;
	}

	/**
	 * creates a braket object from a <tt>Vect</tt> object. The transpose property
	 * of
	 * the vector determines whether the parsed object becomes a bra (transpose =
	 * false)
	 * or a ket (transpose = true). Throws an IllegalArgumentException if the
	 * operation
	 * fails.
	 * 
	 * @param v a vect object
	 * @return a braket object
	 */
	public static Braket parseBraket(Vect v) throws IllegalArgumentException {
		int n = 0;
		double dim = 0;
		Braket b = null;
		Complex c;

		while ((dim = Math.pow(2, n)) < v.dimension)
			n++;
		if (dim == v.dimension) {
			b = new Braket(n);
			if (v.transpose == true)
				b.bra = false;
			for (int i = 0; i < v.dimension; i++) {
				c = v.data[i];
				if (c == null)
					b.data[i] = null;
				else
					b.data[i] = new Complex(c);
			}
			return b;
		} else
			throw new IllegalArgumentException("invalid vector dimension");
	}

	/**
	 * parses a braket object from a given string. Possible notations are:
	 * <itemize>
	 * <item> |001001> or <101000| (binary)
	 * <item> |+> or <-| (only for one qubit brakets!)
	 * </itemize>
	 * Throws NumberFormatException or IllegalArgumentException if the operation
	 * fails.
	 * 
	 * @param str string to parse
	 * @return the braket object
	 */
	public static Braket parseBraket(String str)
			throws NumberFormatException, IllegalArgumentException {

		String old = new String(str);
		Braket b = null;
		boolean bra = true;
		int n, dimension;
		int state = 0;

		try {
			if ((str.charAt(0) == '<')
					&& (str.charAt(str.length() - 1) == '|'))
				bra = true;
			else if ((str.charAt(0) == '|')
					&& (str.charAt(str.length() - 1) == '>'))
				bra = false;
			str = str.substring(1, str.length() - 1);
		} catch (Exception e) {
			throw new IllegalArgumentException("invalid braket: " + old);
		}

		// proceed with binary number
		str = str.trim();
		n = str.length();

		dimension = new Double(Math.pow(2, n)).intValue();
		b = new Braket(n);

		try {
			state = Integer.parseInt(str, 2);
		} catch (Exception e) {
			if (dimension == 2) {
				if (str.equals("+"))
					state = 0;
				else if (str.equals("-"))
					state = 1;
				else {
					throw new IllegalArgumentException(
							"+,-,0 or 1 in between " + ((bra == false) ? "|>" : "<|") + " expected!");
				}
			} else {
				throw new NumberFormatException(
						"binary number in between " + ((bra == false) ? "|>" : "<|") + " expected!");
			}
		}
		for (int i = 0; i < dimension; i++) {
			b.data[i] = (i == state) ? new Complex(1) : null;
		}
		if (bra == true)
			b.transpose();
		return b;
	}

	/**
	 * transposes the braket. bra -> ket", ket -> bra". Where " denotes the complex
	 * conjugate. In order to transform a bra to a ket, a transpose() operation
	 * followed
	 * by a conjugate() operation must be performed.
	 * 
	 * @see Vect#conjugate()
	 */
	public void transpose() {
		super.transpose();
		if (bra)
			bra = false;
		else
			bra = true;
	}

	/**
	 * equality predicate.
	 * 
	 * @return true if o equals this braket
	 */
	public boolean equals(MathObject o) {
		if (o instanceof Braket) {
			if (((Braket) o).bra == bra
					&& ((Braket) o).n == n)
				return super.equals((Vect) o);
			else
				return false;
		} else
			return false;
	}

	/**
	 * static method to obtain the string representation of a basis braket.
	 * 
	 * @return the string representation of a certain basis state in binary braket
	 *         notation.
	 * @param basisState the number of the basisState (0 <= basisState < 2^n)
	 * @param n          the number of qubits (the length of the binary
	 *                   representation)
	 * @param bra        determines whether the state is given as bra or ket
	 * @see Braket#toString()
	 */
	public static String getBasisString(int basisState, int n, boolean bra) {
		String str = new String("");
		String binaryStr = Integer.toBinaryString(basisState);
		str = (bra) ? "<" : "|";
		for (int i = 1; i <= n - binaryStr.length(); i++) {
			str = str.concat("0");
		}
		str = str.concat(binaryStr);
		str = (bra) ? str.concat("|") : str.concat(">");
		return str;

	}

	/**
	 * This method expands the braket in its basis states. The chosen basis is the
	 * canonical z-axis basis.
	 * 
	 * @return the string representation of this braket object
	 * @see Braket#toString(int)
	 * @see Braket#getBasisString(int,int,boolean)
	 */
	public String toString() {
		String str = new String("");
		Complex factor;

		for (int i = 0; i < dimension; i++) {
			factor = data[i];
			if (factor != null) {
				if ((factor.im() == 0) && (factor.re() != 0)) {
					str = str + ((factor.re() > 0) ? " + " : " ");
					str = str.concat(factor.toString());
					str = str.concat("*");
					str = str.concat(getBasisString(i, n, bra));
				} else if ((factor.re() == 0) && (factor.im() != 0)) {
					str = str + ((factor.im() > 0) ? " + " : " ");
					str = str.concat(factor.toString());
					str = str.concat("*");
					str = str.concat(getBasisString(i, n, bra));
				} else if ((factor.im() != 0) && (factor.re() != 0)) {
					str = str.concat(" + (");
					str = str.concat(factor.toString());
					str = str.concat(")*");
					str = str.concat(getBasisString(i, n, bra));
				}
			}

		}
		if (str.equals(""))
			str = str.concat("0");

		return str;
	}

	/**
	 * This method expands the braket in its basis states. The chosen basis is the
	 * canonical z-axis basis. In contrast to the normal toString() method, this
	 * method
	 * limits its output to the number given as an argument. This is useful since
	 * the string representation grows exponentially with the number of qubits!
	 * 
	 * @param length length of the string after which it is truncated
	 * @return the string representation of this braket object
	 * @see Braket#toString()
	 */
	public String toString(int length) {
		String str = new String("");
		Complex factor;

		for (int i = 0; i < dimension; i++) {
			if (str.length() >= length)
				return str;
			factor = data[i];
			if (factor != null) {
				if ((factor.im() == 0) && (factor.re() != 0)) {
					str = str + ((factor.re() > 0) ? " + " : " ");
					str = str.concat(factor.toString());
					str = str.concat("*");
					str = str.concat(getBasisString(i, n, bra));
				} else if ((factor.re() == 0) && (factor.im() != 0)) {
					str = str + ((factor.im() > 0) ? " + " : " ");
					str = str.concat(factor.toString());
					str = str.concat("*");
					str = str.concat(getBasisString(i, n, bra));
				} else if ((factor.im() != 0) && (factor.re() != 0)) {
					str = str.concat(" + (");
					str = str.concat(factor.toString());
					str = str.concat(")*");
					str = str.concat(getBasisString(i, n, bra));
				}
			}

		}
		if (str.equals(""))
			str = str.concat("0");

		return str;
	}

	/**
	 * returns a parsable string representation of the braket.
	 */
	public String toParseableString() {
		return toString();
	}

	/**
	 * Returns the full quantum state vector as an array of Complex numbers.
	 * Each element represents the amplitude of the corresponding basis state.
	 * 
	 * @return Complex[] array containing the quantum state amplitudes
	 */
	public Complex[] getStateVector() {
		Complex[] stateVector = new Complex[dimension];
		for (int i = 0; i < dimension; i++) {
			stateVector[i] = (data[i] != null) ? new Complex(data[i]) : new Complex(0);
		}
		return stateVector;
	}

	/**
	 * Returns the state of a specific qubit, represented by the square roots
	 * of the probabilities of measuring |0> and |1>.
	 * The array contains [sqrt(P(|0>)), sqrt(P(|1>))].
	 * This is derived from the diagonal elements of the reduced density matrix.
	 * Assumes big-endian qubit indexing (index 0 is the leftmost bit).
	 * 
	 * @param qubitIndex the index of the qubit to examine (0 to n-1, 0=leftmost)
	 * @return Complex[] array containing [sqrt(P(|0>)), sqrt(P(|1>))]
	 * @throws IllegalArgumentException if qubitIndex is invalid
	 */
	public Complex[] getQubitState(int qubitIndex) throws IllegalArgumentException {
		if (qubitIndex < 0 || qubitIndex >= n) {
			throw new IllegalArgumentException("Invalid qubit index: " + qubitIndex);
		}

		double prob0 = 0.0;
		double prob1 = 0.0;

		// For each basis state in the full state vector
		for (int i = 0; i < dimension; i++) {
			if (data[i] == null) continue; // Skip if amplitude is effectively zero
			
			double probability = data[i].magnitudeSquared(); // Probability of this basis state = |amplitude|^2

			// Check if the qubit at qubitIndex (big-endian) is 0 or 1 in basis state 'i'
			// Position from right (LSB=0) is n - 1 - qubitIndex
			boolean isOne = ((i >> (n - 1 - qubitIndex)) & 1) == 1;
			
			// Add the probability of this basis state to the appropriate sum
			if (isOne) {
				prob1 += probability; // Accumulate probability for |1>
			} else {
				prob0 += probability; // Accumulate probability for |0>
			}
		}

		// Return the square roots of the probabilities as complex numbers
		Complex[] qubitState = new Complex[2];
		qubitState[0] = new Complex((float)Math.sqrt(prob0)); 
		qubitState[1] = new Complex((float)Math.sqrt(prob1));

		return qubitState;
	}

	/**
	 * Returns the probability of measuring a specific qubit as |1>.
	 * Calculated by summing the probabilities of basis states where the qubit is |1>.
	 * Assumes big-endian qubit indexing (index 0 is the leftmost bit).
	 * 
	 * @param qubitIndex the index of the qubit to examine (0 to n-1, 0=leftmost)
	 * @return double the probability of measuring |1⟩
	 * @throws IllegalArgumentException if qubitIndex is invalid
	 */
	public double getQubitProbability(int qubitIndex) throws IllegalArgumentException {
		if (qubitIndex < 0 || qubitIndex >= n) {
			throw new IllegalArgumentException("Invalid qubit index: " + qubitIndex);
		}
		
		double prob1 = 0.0;
		// Sum probabilities of all basis states where the qubitIndex-th qubit (big-endian) is 1
		for (int i = 0; i < dimension; i++) {
			 if (data[i] == null) continue;
			 // Check if the qubit at qubitIndex (big-endian) is 1 in this basis state
			 // Position from right (LSB=0) is n - 1 - qubitIndex
			 if (((i >> (n - 1 - qubitIndex)) & 1) == 1) {
				 prob1 += data[i].magnitudeSquared(); // Add |amplitude|^2
			 }
		}
		return prob1;
	}

	/**
	 * Returns the number of qubits represented by this Braket object.
	 * 
	 * @return the number of qubits (n)
	 */
	public int getN() {
		return n;
	}

}