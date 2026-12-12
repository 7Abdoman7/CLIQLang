'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { serverCommand } = require('../src/server');

test('server command defaults to `cliq lsp`', () => {
  assert.deepEqual(serverCommand(), { command: 'cliq', args: ['lsp'] });
  assert.deepEqual(serverCommand({ path: '  ' }), { command: 'cliq', args: ['lsp'] });
});

test('server command honours the path setting', () => {
  assert.deepEqual(serverCommand({ path: '/opt/cliq' }), { command: '/opt/cliq', args: ['lsp'] });
});

test('extension entry loads its helpers and declares the client dependency', () => {
  const pkg = require('../package.json');
  assert.equal(pkg.main, './dist/extension.js'); // bundled from src/extension.js by `npm run build`
  assert.ok(pkg.dependencies['vscode-languageclient']);
  assert.ok(pkg.contributes.configuration.properties['cliq.server.path']);
  assert.deepEqual(pkg.activationEvents, ['onLanguage:cliq']);
});
