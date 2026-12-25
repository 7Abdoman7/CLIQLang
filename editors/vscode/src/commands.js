'use strict';
// Pure helpers that build the shell command lines the extension types into a terminal.
// Kept free of the vscode module so they can be tested without VS Code.

/** Characters a terminal acts on instead of typing: control codes and line separators. */
const CONTROL = /[\u0000-\u001F\u007F-\u009F\u2028\u2029]/;

/**
 * Quote one argument for the shell that will run it, so that the program gets it unchanged.
 * Throws when the argument has a character that no quoting can carry through a terminal.
 */
function quote(arg, shell = 'posix') {
  const s = String(arg);
  if (CONTROL.test(s)) throw new Error('it has a control character, which cannot be typed in a terminal');
  if (shell === 'cmd') {
    // cmd replaces %NAME% inside quotes too, so each % stands outside them, after a caret.
    return /^[\w@+=:,./\\-]+$/.test(s) ? s : `"${s.replace(/"/g, '""').replace(/%/g, '"^%"')}"`;
  }
  if (shell === 'powershell') {
    // PowerShell reads the curly single quotes as quotes as well, and splits -a.b and a,b in two.
    return /^(?!-.*[.:])[\w+=:./\\-]+$/.test(s) ? s : `'${s.replace(/['\u2018-\u201B]/g, '$&$&')}'`;
  }
  if (/^[\w@%+=:,./-]+$/.test(s)) return s;
  // fish keeps the backslash special inside single quotes; the other shells do not.
  return shell === 'fish' ? `'${s.replace(/[\\']/g, '\\$&')}'` : `'${s.replace(/'/g, `'\\''`)}'`;
}

/** Which family of shell a shell executable belongs to: posix, fish, powershell or cmd. */
function shellKind(shellPath = '', platform = process.platform) {
  const name = String(shellPath).replace(/\\/g, '/').split('/').pop().toLowerCase().replace(/\.exe$/, '');
  if (name === 'pwsh' || name === 'powershell') return 'powershell';
  if (name === 'cmd' || name === 'fish') return name;
  return platform === 'win32' && !name ? 'powershell' : 'posix';
}

/** `cliq <file> <args...>` as one line for the given shell. */
function commandLine({ cliq = 'cliq', args = [], shell = 'posix' } = {}) {
  const exe = quote(cliq, shell);
  // PowerShell needs `&` to run a quoted program path.
  const call = shell === 'powershell' && exe !== cliq ? `& ${exe}` : exe;
  return [call, ...args.map((a) => quote(a, shell))].join(' ');
}

/** The ways "CLIQ: Run with Backend" can run a circuit. */
const BACKENDS = [
  { id: 'statevector', label: 'State vector', detail: 'The default simulator, up to 24 qubits. Prints JSON.', needsShots: true },
  { id: 'density', label: 'Density matrix', detail: 'Exact noise, up to 13 qubits. Prints JSON.', needsShots: false },
  { id: 'stabilizer', label: 'Stabilizer', detail: 'Clifford circuits (H, S, CNOT, ...) with thousands of qubits.', needsShots: true },
  { id: 'mps', label: 'Matrix product state', detail: 'Circuits with little entanglement, tens to hundreds of qubits.', needsShots: true },
  { id: 'vqe', label: 'VQE', detail: 'Tune the `@` angles to find the lowest energy of a Hamiltonian.', needsShots: false },
];

/** Arguments (after the file) for one entry of BACKENDS. */
function backendArgs(id, { shots, bondDim } = {}) {
  const shotArgs = shots ? ['--shots', String(shots)] : [];
  switch (id) {
    case 'statevector': return ['--json', ...shotArgs];
    case 'density': return ['--density', '--json'];
    case 'stabilizer': return ['--backend', 'stabilizer', '--json', '--no-state', ...shotArgs];
    case 'mps': return ['--backend', 'mps', ...(bondDim ? ['--bond-dim', String(bondDim)] : []), '--json', '--no-state', ...shotArgs];
    case 'vqe': return ['--vqe'];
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
    case 'doctor': return ['doctor'];
    default: throw new Error(`unknown report "${kind}"`);
  }
}

module.exports = { quote, shellKind, commandLine, BACKENDS, backendArgs, DEVICES, reportArgs };
