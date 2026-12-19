#!/usr/bin/env bash
# Régénère le code, rend les exemples des deux côtés et compare leur DOM.
set -euo pipefail
cd "$(dirname "$0")/../.."
node=.tools/node/node.exe
$node tools/codegen/port.mjs components | head -1
$node tools/codegen/port.mjs examples | head -1
cargo fmt
[ -f target/parity/react.json ] || (cd tools/parity && ../../$node oracle.mjs)
RUSTFLAGS="--cfg erase_components" cargo run -q -p rustui-examples --features ssr,serde_json --bin render-examples > target/parity/leptos.json
# Feuilles de style des bancs visuels : les classes des nouveaux exemples doivent y etre avant toute capture.
css=target/parity/css
mkdir -p $css
[ -e $css/node_modules ] || $node -e 'require("fs").symlinkSync(require("path").resolve(".tools/oracle/node_modules"), process.argv[1], "junction")' $css/node_modules
for side in react rust; do
  cp tools/parity/css/$side.in.css $css/
  $node $css/node_modules/@tailwindcss/cli/dist/index.mjs -i $css/$side.in.css -o $css/$side.css > $css/$side.log 2>&1 || { cat $css/$side.log; exit 1; }
done
(cd tools/parity && ../../$node compare.mjs "$@")
