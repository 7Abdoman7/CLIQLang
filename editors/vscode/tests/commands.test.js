'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { quote, shellKind, plain, commandLine, BACKENDS, backendArgs, DEVICES, reportArgs, terminalArgs } = require('../src/commands');

test('plain words and paths stay unquoted', () => {
  assert.equal(quote('bell.cliq'), 'bell.cliq');
  assert.equal(quote('/home/me/q/bell.cliq'), '/home/me/q/bell.cliq');
  assert.equal(quote('--shots'), '--shots');
});

test('POSIX quoting survives spaces, quotes and shell metacharacters', () => {
  assert.equal(quote('my circuit.cliq'), "'my circuit.cliq'");
  assert.equal(quote("it's.cliq"), "'it'\\''s.cliq'");
  assert.equal(quote('$(rm -rf ~).cliq'), "'$(rm -rf ~).cliq'");
  assert.equal(quote('a;b'), "'a;b'");
  assert.equal(quote(''), "''");
});

test('PowerShell and cmd quote their own way', () => {
  assert.equal(quote('C:\\my dir\\a.cliq', 'powershell'), "'C:\\my dir\\a.cliq'");
  assert.equal(quote("it's", 'powershell'), "'it''s'");
  assert.equal(quote('C:\\my dir\\a.cliq', 'cmd'), '"C:\\my dir\\a.cliq"');
  assert.equal(quote('C:\\q\\a.cliq', 'cmd'), 'C:\\q\\a.cliq');
});

test('shell kind from the shell path', () => {
  assert.equal(shellKind('/bin/bash'), 'posix');
  assert.equal(shellKind('/usr/bin/zsh'), 'posix');
  assert.equal(shellKind('C:\\Program Files\\PowerShell\\7\\pwsh.exe'), 'powershell');
  assert.equal(shellKind('C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe'), 'powershell');
  assert.equal(shellKind('C:\\Windows\\System32\\cmd.exe'), 'cmd');
  for (const p of ['/usr/bin/fish', '/bin/ksh93', '/bin/zsh-5.9', 'C:\\Program Files\\Git\\bin\\bash.exe', 'C:\\Windows\\System32\\wsl.exe']) assert.equal(shellKind(p), 'posix', p);
  for (const p of ['/usr/bin/pwsh-preview', '/usr/bin/pwsh-lts', 'powershell_ise.exe']) assert.equal(shellKind(p), 'powershell', p);
  for (const p of ['/usr/bin/nu', '/usr/bin/elvish', '/bin/tcsh', '/usr/local/bin/my-shell']) assert.equal(shellKind(p), 'other', p);
  assert.equal(shellKind('', 'win32'), 'powershell');
  assert.equal(shellKind('', 'linux'), 'posix');
});

test('a message shows text as it is, without links', () => {
  assert.equal(plain('no such file: a.cliq (line 2) [3]'), 'no such file: a.cliq (line 2) [3]');
  for (const t of ['[a](https://example.com)', '[a](command:b)', '[[a](b)](c)', '](](']) assert.doesNotMatch(plain(t), /\]\(/);
});

test('every message with text from outside goes through plain()', () => {
  const source = fs.readFileSync(path.join(__dirname, '../src/extension.js'), 'utf8');
  const messages = [...source.matchAll(/show(?:Error|Warning|Information)Message\(\s*(.*)/g)].map((m) => m[1]);
  assert.ok(messages.length > 4);
  for (const m of messages) if (m.includes('${')) assert.match(m, /^plain\(/, m);
});

test('command lines', () => {
  assert.equal(commandLine({ args: ['bell.cliq'] }), 'cliq bell.cliq');
  assert.equal(commandLine({ args: ['a b.cliq', '--vqe'] }), "cliq 'a b.cliq' --vqe");
  // a program path with spaces needs & in PowerShell, and nothing special elsewhere
  assert.equal(
    commandLine({ cliq: 'C:\\Program Files\\cliq\\cliq.exe', args: ['a.cliq'], shell: 'powershell' }),
    "& 'C:\\Program Files\\cliq\\cliq.exe' a.cliq");
  assert.equal(
    commandLine({ cliq: 'C:\\Program Files\\cliq\\cliq.exe', args: ['a.cliq'], shell: 'cmd' }),
    '"C:\\Program Files\\cliq\\cliq.exe" a.cliq');
  assert.equal(commandLine({ cliq: 'cliq', args: ['check', 'x.cliq'], shell: 'powershell' }), 'cliq check x.cliq');
});

test('every backend has arguments, and unknown ones are refused', () => {
  for (const b of BACKENDS) assert.ok(Array.isArray(backendArgs(b.id, { shots: 10 })), b.id);
  assert.deepEqual(backendArgs('statevector', { shots: 100 }), ['--json', '--shots', '100']);
  assert.deepEqual(backendArgs('statevector', {}), ['--json']);
  assert.deepEqual(backendArgs('density'), ['--density', '--json']);
  assert.deepEqual(backendArgs('stabilizer', { shots: 5 }), ['--backend', 'stabilizer', '--json', '--no-state', '--shots', '5']);
  assert.deepEqual(backendArgs('mps', { shots: 5, bondDim: '16' }),
    ['--backend', 'mps', '--bond-dim', '16', '--json', '--no-state', '--shots', '5']);
  assert.deepEqual(backendArgs('vqe'), ['--vqe']);
  assert.deepEqual(backendArgs('vqe-mitigate'), ['--vqe', '--mitigate', 'readout,zne']);
  assert.deepEqual(backendArgs('mitigate', { observable: 'Z0 Z1', method: 'zne' }), ['--expect', 'Z0 Z1', '--mitigate', 'zne']);
  assert.throws(() => backendArgs('gpu'), /unknown backend/);
});

test('report commands are read-only and name the file and device', () => {
  assert.deepEqual(reportArgs('estimate', 'a.cliq'), ['estimate', 'a.cliq']);
  assert.deepEqual(reportArgs('estimate', 'a.cliq', { shots: 50 }), ['estimate', 'a.cliq', '--shots', '50']);
  assert.deepEqual(reportArgs('preflight', 'a.cliq', { device: 'ibm:ibm_fez' }), ['preflight', 'a.cliq', '--device', 'ibm:ibm_fez']);
  assert.deepEqual(reportArgs('devices'), ['devices']);
  assert.deepEqual(reportArgs('tokens', 'a.cliq'), ['tokens', 'a.cliq']);
  assert.deepEqual(reportArgs('explain', 'a.cliq'), ['explain', 'a.cliq']);
  assert.deepEqual(reportArgs('stats', 'a.cliq'), ['stats', 'a.cliq']);
  assert.deepEqual(reportArgs('noise', 'a.cliq'), ['noise', 'a.cliq']);
  assert.deepEqual(reportArgs('doctor'), ['doctor']);
  assert.throws(() => reportArgs('preflight', 'a.cliq'), /device is needed/);
  assert.throws(() => reportArgs('run', 'a.cliq'), /unknown report/);
  // the editor never builds a command that submits: no `run`, no `--yes`
  for (const kind of ['estimate', 'preflight', 'devices', 'tokens', 'explain', 'stats', 'noise', 'doctor']) {
    const args = reportArgs(kind, 'a.cliq', { device: 'ionq:simulator' });
    assert.ok(!args.includes('run') && !args.includes('--yes'), kind);
  }
  for (const d of DEVICES) assert.match(d.id, /^(ibm|ionq|braket):\S+$/);
});

test('the settings cannot answer a submission question for the user', () => {
  assert.deepEqual(terminalArgs(['--device', '--seed', '--device', 'ionq:qpu.forte-1', '--yes']),
    ['--device', '--seed', '--device', 'ionq:qpu.forte-1']);
  assert.deepEqual(terminalArgs(['-y', '--yes', '--yes=no', '--seed', '7']), ['--seed', '7']);
  assert.deepEqual(terminalArgs('--yes'), []);
});

