// A two-qubit state-vector simulator, only for the scroll demo, so the bars show numbers a simulator produced.
// Basis order is CLIQ's: the first digit of |ab> is qubit 0.
export type Amp = [number, number, number, number] // |00>, |01>, |10>, |11> (real amplitudes are enough for H and CNOT)

export const initial: Amp = [1, 0, 0, 0]

/** H on qubit 0 */
export function h0(s: Amp): Amp {
  const r = Math.SQRT1_2
  return [(s[0] + s[2]) * r, (s[1] + s[3]) * r, (s[0] - s[2]) * r, (s[1] - s[3]) * r]
}
/** X on qubit 1 controlled by qubit 0 (CLIQ: `X [0] [1]`) */
export function cx01(s: Amp): Amp {
  return [s[0], s[1], s[3], s[2]]
}
export const probs = (s: Amp) => s.map((a) => a * a) as Amp
export const labels = ['|00⟩', '|01⟩', '|10⟩', '|11⟩']

export const bell = cx01(h0(initial))
