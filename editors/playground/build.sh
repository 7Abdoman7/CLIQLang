#!/usr/bin/env bash
# Builds the playground into web/: cliq.wasm (from wasm/) and examples.json (from docs/examples).
# Needs: rustup target add wasm32-unknown-unknown, and Node 18+.
set -euo pipefail
cd "$(dirname "$0")"
(cd wasm && cargo build --release --locked --target wasm32-unknown-unknown)
cp "${CARGO_TARGET_DIR:-wasm/target}/wasm32-unknown-unknown/release/cliq_wasm.wasm" web/cliq.wasm
node -e '
const fs = require("fs"), path = require("path");
const dir = "../../docs/examples";
const ex = fs.readdirSync(dir).filter(f => f.endsWith(".cliq")).sort()
  .map(f => [f.replace(/\.cliq$/, ""), fs.readFileSync(path.join(dir, f), "utf8")])
  .filter(([, src]) => !src.includes("@") && !/^\s*CHIP\s+file\s/m.test(src));   // VQE knobs and chip files need the command line
fs.writeFileSync("web/examples.json", JSON.stringify(ex));
console.log(ex.length + " examples");
'
ls -l web/cliq.wasm
