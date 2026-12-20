#!/usr/bin/env bash

# Build the package of WebAssembly. It has a build for browsers and one for Node, which loads
# itself, and Node is directed to the latter. The package is named after the crate it is for, not
# after the one that makes it.

set -euo pipefail

cd "$(dirname "$0")"

rm -rf wasm/pkg
wasm-pack build --scope the-type-founders --target web --out-dir pkg/web --out-name unicode_ranges wasm
wasm-pack build --scope the-type-founders --target nodejs --out-dir pkg/node --out-name unicode_ranges wasm

cd wasm/pkg
mv web/package.json web/README.md .
rm web/.gitignore node/.gitignore node/package.json node/README.md
echo '{ "type": "module" }' > web/package.json
echo '{ "type": "commonjs" }' > node/package.json
npm pkg delete main types sideEffects
npm pkg set name=@the-type-founders/unicode-ranges
npm pkg set --json 'files=["node", "web"]'
npm pkg set --json 'exports={
  ".": {
    "node": { "types": "./node/unicode_ranges.d.ts", "default": "./node/unicode_ranges.js" },
    "default": { "types": "./web/unicode_ranges.d.ts", "default": "./web/unicode_ranges.js" }
  }
}'
