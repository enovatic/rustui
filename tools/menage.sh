#!/usr/bin/env bash
# Vide les caches de compilation quand ils depassent un plafond : cargo ne supprime jamais les anciens.
#   tools/menage.sh [plafond en Go, 15 par defaut]
set -euo pipefail
cd "$(dirname "$0")/.."
plafond=${1:-15}
caches=(target/debug target/wasm32-unknown-unknown target/release/build target/release/incremental)
poids=$(du -scBG "${caches[@]}" 2>/dev/null | tail -1 | cut -dG -f1) || true
if [ "${poids:-0}" -gt "$plafond" ]; then
  echo "caches de compilation : ${poids} Go, supprimes"
  rm -rf "${caches[@]}"
fi
