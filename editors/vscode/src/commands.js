'use strict';
// Pure helpers that build the shell command lines the extension types into a terminal.
// Kept free of the vscode module so they can be tested without VS Code.

/** Characters a terminal acts on instead of typing: control codes and line separators. */
const CONTROL = /[\u0000-\u001F\u007F-\u009F\u2028\u2029]/;

/**
 * Quote one argument for the shell that will run it, so that the program gets it unchanged.
 * Throws when that cannot be done.
 */
function quote(arg, shell = 'posix') {
  const s = String(arg);
  if (CONTROL.test(s)) throw new Error('a control character cannot be typed in a terminal');
  if (shell === 'cmd') {
    // cmd replaces %NAME% inside quotes too, so each % stands outside them, after a caret.
    return /^[\w@+=:,./\\-]+$/.test(s) ? s : `"${s.replace(/"/g, '""').replace(/%/g, '"^%"')}"`;
  }
  if (shell === 'powershell') {
    // PowerShell reads the curly single quotes as quotes as well, and splits -a.b and a,b in two.
    return /^(?!-.*[.:])[\w+=:./\\-]+$/.test(s) ? s : `'${s.replace(/['\u2018-\u201B]/g, '$&$&')}'`;
  }
  if (shell === 'posix') {
    // Quotes and backslashes stand outside the quotes, where fish and the POSIX shells read them alike.
    return /^[\w@%+=:,./-]+$/.test(s) ? s : `'${s.replace(/['\\]/g, "'\\$&'")}'`;
  }
  // Single quotes keep everything but these as it is in the other shells.
  const special = s.match(/['"\u2018-\u201F`$!&|;<>^%#(){}]/);
  if (special) throw new Error(`the terminal's shell may not read ${special[0]} as a plain character`);
  return /^[\w+=:./-]+$/.test(s) ? s : `'${s}'`;
}

/** Which family of shell a shell executable belongs to: posix (with fish), powershell, cmd or other. */
function shellKind(shellPath = '', platform = process.platform) {
  const name = String(shellPath).replace(/\\/g, '/').split('/').pop().toLowerCase().replace(/\.exe$/, '');
  if (!name) return platform === 'win32' ? 'powershell' : 'posix';
  if (/^(pwsh|powershell)/.test(name)) return 'powershell';
  if (name === 'cmd') return 'cmd';
  return /^(sh|bash|rbash|zsh|dash|ash|ksh|mksh|fish|git-bash|busybox|wsl)([-.\d].*)?$/.test(name) ? 'posix' : 'other';
}

/** Text for a VS Code message, in which `[a](b)` would become a link. */
function plain(text) {
  return String(text).replace(/\]\(/g, '] (');
}

/** `cliq <file> <args...>` as one line for the given shell. */
function commandLine({ cliq = 'cliq', args = [], shell = 'posix' } = {}) {
  const exe = quote(cliq, shell);
  // PowerShell needs `&` to run a quoted program path.
  const call = shell === 'powershell' && exe !== cliq ? `& ${exe}` : exe;
  return [call, ...args.map((a) => quote(a, shell))].join(' ');
}

/**
 * `cliq.run.extraArgs` for a run in the terminal: without `--yes` and `-y` (or anything with a quote, which old PowerShell can split into
 * one of them), so that a submission to a
 * device is always confirmed by typing in the terminal.
 */
function terminalArgs(extra) {
  return Array.isArray(extra) ? extra.map(String).filter((a) => !/^(-y|--yes(=.*)?)$|["']/s.test(a)) : [];
}

/** The ways "CLIQ: Run with Backend" can run a circuit. */
const BACKENDS = [
  { id: 'statevector', label: 'State vector', detail: 'The default simulator, up to 24 qubits. Prints JSON.', needsShots: true },
  { id: 'density', label: 'Density matrix', detail: 'Exact noise, up to 13 qubits. Prints JSON.', needsShots: false },
  { id: 'stabilizer', label: 'Stabilizer', detail: 'Clifford circuits (H, S, CNOT, ...) with thousands of qubits.', needsShots: true },
  { id: 'mps', label: 'Matrix product state', detail: 'Circuits with little entanglement, tens to hundreds of qubits.', needsShots: true },
  { id: 'vqe', label: 'VQE', detail: 'Tune the `@` angles to find the lowest energy of a Hamiltonian.', needsShots: false },
  { id: 'vqe-mitigate', label: 'VQE with error mitigation', detail: 'VQE of a circuit with NOISE lines, with readout and zero-noise correction of the energy.', needsShots: false },
  { id: 'mitigate', label: 'Error mitigation', detail: 'Take noise back out of an average value such as Z0 Z1. Needs NOISE lines, up to 13 qubits.', needsShots: false },
];

/** The choices of `--mitigate`. */
const MITIGATIONS = ['readout,zne', 'readout', 'zne'];

/** Arguments (after the file) for one entry of BACKENDS. */
function backendArgs(id, { shots, bondDim, observable = 'Z0', method = MITIGATIONS[0] } = {}) {
  const shotArgs = shots ? ['--shots', String(shots)] : [];
  switch (id) {
    case 'statevector': return ['--json', ...shotArgs];
    case 'density': return ['--density', '--json'];
    case 'stabilizer': return ['--backend', 'stabilizer', '--json', '--no-state', ...shotArgs];
    case 'mps': return ['--backend', 'mps', ...(bondDim ? ['--bond-dim', String(bondDim)] : []), '--json', '--no-state', ...shotArgs];
    case 'vqe': return ['--vqe'];
    case 'vqe-mitigate': return ['--vqe', '--mitigate', 'readout,zne'];
    case 'mitigate': return ['--expect', observable, '--mitigate', method, ...shotArgs];
    default: throw new Error(`unknown backend "${id}"`);
  }
}

/** Devices offered by "CLIQ: Check for a Quantum Device"; any `provider:device` can be typed instead. */
const DEVICES = [
  { id: 'ionq:simulator', label: 'IonQ simulator (free)', detail: '29 qubits, any pair of qubits' },
  { id: 'ibm:ibm_fez', label: 'IBM ibm_fez', detail: '156 qubits, heavy-hex connectivity, native gates cz rz sx x' },
  { id: 'ibm:ibm_torino', label: 'IBM ibm_torino', detail: '133 qubits' },
  { id: 'ionq:qpu.forte-1', label: 'IonQ Forte 1', detail: '36 trapped-ion qubits' },
  { id: 'braket:sv1', label: 'Amazon Braket SV1 simulator', detail: '34 qubits, billed by the minute' },
];

/** The arguments of the read-only report commands. None of them can submit a job. */
function reportArgs(kind, file, { device, shots } = {}) {
  const shotArgs = shots ? ['--shots', String(shots)] : [];
  switch (kind) {
    case 'estimate': return ['estimate', file, ...shotArgs];
    case 'preflight':
      if (!device) throw new Error('a device is needed');
      return ['preflight', file, '--device', device, ...shotArgs];
    case 'devices': return ['devices'];
    case 'tokens': return ['tokens', file];
    case 'explain': return ['explain', file];
    case 'stats': return ['stats', file];
    case 'noise': return ['noise', file];
    case 'doctor': return ['doctor'];
    default: throw new Error(`unknown report "${kind}"`);
  }
}

module.exports = { quote, shellKind, plain, commandLine, MITIGATIONS, BACKENDS, backendArgs, DEVICES, reportArgs, terminalArgs };
