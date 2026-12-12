'use strict';
// Pure helpers for starting `cliq lsp` (kept free of the vscode module so they can be tested).

/** The command line that starts the language server, from the extension's settings. */
function serverCommand(settings = {}) {
  const command = (settings.path && String(settings.path).trim()) || 'cliq';
  return { command, args: ['lsp'] };
}

module.exports = { serverCommand };
