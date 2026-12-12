'use strict';
// Starts a real VS Code with the extension loaded and runs suite/index.js inside it.
// Linux without a display: xvfb-run -a npm run test:integration
// CLIQ_BIN=/path/to/cliq also exercises the language server and the OpenQASM command.
// VSCODE_EXECUTABLE=/path/to/code uses an installed VS Code instead of downloading one.
const path = require('node:path');
const os = require('node:os');
const fs = require('node:fs');
const { runTests } = require('@vscode/test-electron');

(async () => {
  const root = path.resolve(__dirname, '..', '..');
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'cliq-vscode-'));
  fs.writeFileSync(path.join(work, 'bell.cliq'), 'H [0]\nX [0] [1]\n');
  fs.writeFileSync(path.join(work, 'broken.cliq'), 'H [0]\nFOO [1]\n');
  // Do not pick up whatever `cliq` is on this machine's PATH: use the given binary, or none.
  const settings = path.join(work, 'user', 'User');
  fs.mkdirSync(settings, { recursive: true });
  fs.writeFileSync(path.join(settings, 'settings.json'), JSON.stringify({
    'cliq.server.path': process.env.CLIQ_BIN || path.join(work, 'no-such-cliq'),
    'workbench.startupEditor': 'none',
    'telemetry.telemetryLevel': 'off',
  }));
  try {
    await runTests({
      vscodeExecutablePath: process.env.VSCODE_EXECUTABLE || undefined,
      extensionDevelopmentPath: root,
      extensionTestsPath: path.join(__dirname, 'suite', 'index.js'),
      launchArgs: [work, '--disable-extensions', '--disable-workspace-trust',
        '--user-data-dir', path.join(work, 'user'), '--extensions-dir', path.join(work, 'ext')],
      extensionTestsEnv: { CLIQ_TEST_DIR: work, CLIQ_BIN: process.env.CLIQ_BIN || '' },
    });
  } catch (err) {
    console.error('integration tests failed:', err.message);
    process.exitCode = 1;
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
})();
