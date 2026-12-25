const { test } = require('node:test');
const assert = require('node:assert');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { commandLine, quote, shellKind } = require('../src/commands');

// Every argument has to reach the program exactly as it was, whatever is in it. These tests type the line
// into each real shell this computer has, with a program that prints the arguments it got.
const ECHO = path.join(__dirname, 'echo-args.js');
const powershell = (line) => ['-NoLogo', '-NoProfile', '-NonInteractive', '-EncodedCommand', Buffer.from(line, 'utf16le').toString('base64')];
const SHELLS = [
  // These read the line from their input: on Windows an argument for bash loses backslashes on its way there.
  { program: 'bash', args: () => [] },
  { program: 'dash', args: () => [], node: process.execPath.replace(/\\/g, '/') }, // it finds no program by a path with backslashes
  { program: 'zsh', args: () => [] },
  { program: 'fish', args: (line) => ['--no-config', '-c', line] },
  { program: 'tcsh', args: (line) => ['-f', '-c', line] },
  { program: 'elvish', args: (line) => ['-norc', '-c', line] },
  { program: 'xonsh', args: (line) => ['--no-rc', '-c', line] },
  { program: 'pwsh', args: powershell },
  { program: 'powershell.exe', args: powershell },
  { program: 'cmd.exe', args: (line) => ['/d', '/s', '/c', `"${line}"`], options: { windowsVerbatimArguments: true } },
];

const NAMES = [
  'bell.cliq', 'my circuit.cliq', "it's.cliq", "''.cliq", 'a&b.cliq', 'a;b.cliq', 'a,b.cliq', '@a.cliq', '(a).cliq', '{a}.cliq',
  '$HOME.cliq', '$(echo x).cliq', '`echo x`.cliq', '!!.cliq', '~a.cliq', '#a.cliq', '[ab].cliq', 'a^b.cliq', '100%.cliq', '%PATH%.cliq', '%PATH%&%PATH%.cliq',
  '-a.b', '--x=0.5', '--x:y', '@a', 'a=b',
  'Bell\u2019s state.cliq', '\u2018a\u2019.cliq', '\u201Aa\u201B.cliq', '\u201Ca\u201D.cliq', '\u201Ea.cliq',
  '\u062F\u0627\u064A\u0631\u0629.cliq', '\u91CF\u5B50 \u{1F431}.cliq',
];
// Windows allows none of these in a file name.
const POSIX_NAMES = ['a"b.cliq', 'a|b.cliq', 'a>b.cliq', 'a*?.cliq', 'a\\b.cliq', "a\\'b.cliq", "\\'\\'.cliq", 'a\\'];
// The characters that mean something to one of the shells, in every order of three.
const SPECIAL = ["'", '\u2019', '\u201B', '`', '$', '&', ';', '%', ' ', ...(process.platform === 'win32' ? [] : ['\\', '"', '|'])];

for (const shell of SHELLS) {
  const found = !spawnSync(shell.program, shell.args('echo 1'), shell.options).error;
  const kind = shellKind(shell.program);
  test(`${shell.program} passes every file name on unchanged${kind === 'other' ? ', or it is refused' : ''}`, { skip: !found && 'not on this computer' }, () => {
    let names = [...NAMES, ...(process.platform === 'win32' ? [] : POSIX_NAMES)];
    for (const a of SPECIAL) for (const b of SPECIAL) for (const c of SPECIAL) names.push(`x${a}${b}${c}y`);
    if (kind === 'other') {
      names = names.filter((n) => { try { return quote(n, kind); } catch { return false; } });
      for (const n of ['my circuit.cliq', '\u062F\u0627\u064A\u0631\u0629.cliq']) assert.ok(names.includes(n), n);
      if (shell.program === 'xonsh') names = names.filter((n) => !n.includes('\\')); // its strings are Python's
    }
    // Many names on one line, because starting a shell for each would take minutes.
    for (let i = 0; i < names.length; i += 40) {
      const some = names.slice(i, i + 40);
      const line = commandLine({ cliq: shell.node || process.execPath, args: [ECHO, ...some], shell: kind });
      const { stdout, stderr } = spawnSync(shell.program, shell.args(line), { encoding: 'utf8', input: `${line}\n`, ...shell.options });
      assert.deepEqual(stdout.trim().split('\n').map((l) => l.trim()), [JSON.stringify(some).replace(/[^ -~]/g, hex)], stderr);
    }
  });
}

test('a shell this file does not know gets no name that could end the quotes', () => {
  for (const c of `'"\u2018\u2019\u201A\u201B\u201C\u201D\`$!&|;<>^%#(){}`) {
    assert.throws(() => quote(`a${c}b.cliq`, 'other'), /plain character/, c);
  }
});

test('a name with a control character is refused in every shell', () => {
  for (const shell of ['posix', 'powershell', 'cmd', 'other']) {
    for (const c of ['\0', '\x03', '\t', '\n', '\r', '\x15', '\x1B', '\x7F', '\x85', '\x9B', '\u2028', '\u2029']) {
      assert.throws(() => quote(`a${c}b.cliq`, shell), /control character/);
    }
  }
});

function hex(c) { return `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`; }
