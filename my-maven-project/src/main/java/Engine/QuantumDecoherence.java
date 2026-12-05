package Engine;

public class QuantumDecoherence extends MathMap {
	static int decQubit = -1;
	static boolean decayed;

	public static int presetQubit = -1;

	/**
	 * create a measurement map for a full measurement
	 */
	public QuantumDecoherence() {
		decayed = false;
	}

	public MathObject apply(double rate, double decay, MathObject o) {
		if (o instanceof Braket) {
			int qubit;
			if (presetQubit == -1)
				qubit = Mathlib.getRandom().nextInt(((Braket) o).n);
			else
				qubit = presetQubit;

			// decohere!!
			if (Mathlib.getRandom().nextDouble() <= rate) {
				decayed = decohere((Braket) o, 1 - decay, qubit);
				if (decayed) {
					LOG.LOG(0, "qubit " + qubit + " decayed.");
				} else {
					LOG.LOG(0, "qubit " + qubit + " remained.");
				}
				return o;
			} else {
				decayed = false;
				decQubit = -1;
			}
		}
		return o;
	}

	/**
	 * applies a decoherence step to a ket vector. In this method a random number is
	 * generated and compared to the error rate per gate (this value right now is
	 * obtained from the circuit_properties variable). If the random number is
	 * smaller
	 * the method <tt>decohere</tt> is called with a random qubit and the decay
	 * probability specified by the ciruit_properties variable.
	 * 
	 * @param o Braket
	 */
	public MathObject apply(MathObject o) {
		if (o instanceof Braket) {
			MathObject cp = Mathlib.getVar("circuit_properties");
			if (cp != null) {
				Argument rate = ((GateProperty) cp).getProperty("rate");
				if (rate != null) {
					// check for decay probability
					Argument decayProb = ((GateProperty) cp).getProperty("decay");
					double decayVal;
					if (decayProb != null)
						decayVal = ((Complex) decayProb).re();
					else
						decayVal = 0.5;

					double rateVal = ((Complex) rate).re();
					int qubit = Mathlib.getRandom().nextInt(((Braket) o).n);
					// decohere!!
					if (Mathlib.getRandom().nextDouble() <= rateVal) {
						boolean yes = decohere((Braket) o, 1 - decayVal, qubit);
						return o;
					} else {
						decayed = false;
						decQubit = -1;
					}
				}
			}
		}
		return o;
	}

	/**
	 * this method decoheres a given qubit in the ket given as well. With probablity
	 * p the qubit remains in state |1>. The state is renormailzed afterwards.
	 * 
	 * @param q     ket vector
	 * @param p     probability for the state |1> remaining in |1>
	 * @param qubit the qubit to decohere
	 * @see BinaryOp#implicitApply(Gate, Braket, Matrix)
	 * @return true if a decay occured
	 */
	public static boolean decohere(Braket q, double p, int qubit) {
		// draw: if random > p, a decay event occurs
		if (Mathlib.getRandom().nextDouble() > p) {
			int n = q.n;
			int offset = QuantumOperations.pow2(n - qubit - 1);
			boolean anyMoved = false;

			// For each basis index with target bit 0, move amplitude from paired |...1...> to |...0...>
			for (int base = 0; base < q.dimension; base++) {
				if ((base & offset) == 0) {
					int idx1 = base | offset; // same as base but with target bit set to 1
					if (q.data[idx1] != null) {
						Complex moved = q.data[idx1];
						Complex prev = q.data[base];
						
						// Fix: Check for destructive interference
						if (prev != null) {
							Complex sum = prev.plus(moved);
							// If amplitudes cancel out (destructive interference), 
							// use magnitude-based combination instead
							if (sum.magnitude() < 1e-12) {
								// Combine magnitudes to preserve probability
								double prevMag = prev.magnitude();
								double movedMag = moved.magnitude();
								double combinedMag = Math.sqrt(prevMag * prevMag + movedMag * movedMag);
								// Preserve phase of the larger amplitude component
								if (prevMag >= movedMag) {
									double phase = Math.atan2(prev.im(), prev.re());
									q.data[base] = new Complex((float)(combinedMag * Math.cos(phase)), (float)(combinedMag * Math.sin(phase)));
								} else {
									double phase = Math.atan2(moved.im(), moved.re());
									q.data[base] = new Complex((float)(combinedMag * Math.cos(phase)), (float)(combinedMag * Math.sin(phase)));
								}
							} else {
								q.data[base] = sum;
							}
						} else {
							q.data[base] = moved;
						}
						q.data[idx1] = null;
						anyMoved = true;
					}
				}
			}

			if (!anyMoved) {
				decQubit = -1;
				decayed = false;
				return false;
			}

			// Normalize the entire state to maintain unit norm after decay
			q.normalize();
			decQubit = qubit;
			decayed = true;
			return true;
		} else {
			decQubit = -1;
			decayed = false;
			return false;
		}
	}

	/**
	 * returns the last decohered qubit. -1 if nothing happend during last
	 * decoherence
	 * step
	 */
	public static int getLastDecoheredQubit() {
		return decQubit;
	}

	/**
	 * returns true if at the last operation the qubit decayed
	 */
	public static boolean decayOccurred() {
		return decayed;
	}

	/**
	 * string representation of the decoherence map
	 */
	public String toString() {
		return "decoherence";
	}

}
