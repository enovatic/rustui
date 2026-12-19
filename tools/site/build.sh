#!/usr/bin/env bash
# Construit le site dans target/site : pages HTML, WebAssembly et une feuille CSS par style.
#   tools/site/build.sh [--dev]   (--dev : WebAssembly non optimise, plus rapide a compiler)
# Sous-dossier d'un domaine : RUSTUI_BASE=/rustui SITE_OUT=target/pages/rustui tools/site/build.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
node=.tools/node/node.exe
out=${SITE_OUT:-target/site}
export RUSTFLAGS="--cfg erase_components"
# Git Bash prendrait /rustui pour un chemin de fichier.
export MSYS2_ENV_CONV_EXCL=RUSTUI_BASE
tools/menage.sh
profile=wasm-release; dir=wasm-release
if [ "${1:-}" = --dev ]; then profile=dev; dir=debug; fi

mkdir -p $out/css $out/wasm
# Tout est compile avant d'ecrire dans le site : des pages neuves avec l'ancien WebAssembly ne demarrent pas.
cargo build -q -p rustui-site --features ssr
cargo build -q -p rustui-site --lib --features hydrate --target wasm32-unknown-unknown --profile $profile
cargo build -q -p rustui-dashboards --lib --features csr --target wasm32-unknown-unknown --profile $profile
cp -r crates/rustui-site/public/. $out/
cargo run -q -p rustui-site --features ssr -- build $out
for module in rustui_site rustui_dashboards; do
  .tools/cargo/bin/wasm-bindgen.exe --target web --no-typescript --remove-name-section --remove-producers-section --out-dir $out/wasm target/wasm32-unknown-unknown/$dir/$module.wasm
done

# Tailwind cherche son paquet a partir de la feuille d'entree : elle est ecrite a cote de node_modules.
css=target/parity/css
for style in ${STYLES:-nova vega maia lyra mira luma sera rhea}; do
  printf '@import "tailwindcss" source(none);\n@import "../../../crates/rustui/styles/style-%s.css" layer(base);\n@import "../../../crates/rustui/styles/base.css";\n@import "../../../crates/rustui-site/styles/site.css";\n' $style > $css/site-$style.in.css
  $node $css/node_modules/@tailwindcss/cli/dist/index.mjs -i $css/site-$style.in.css -o $out/css/$style.css --minify > $css/site-$style.log 2>&1 || { cat $css/site-$style.log; exit 1; }
  # Sans effet a la racine d'un domaine.
  sed -i "s#url(\(['\"]\?\)/fonts/#url(\1${RUSTUI_BASE:-}/fonts/#g" $out/css/$style.css
done
for f in $out/wasm/*.wasm $out/css/*.css; do gzip -9 -c $f | wc -c | awk -v f=$(basename $f) '{print f " gzip : " int($1/1024) " Ko"}'; done
