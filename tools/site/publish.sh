#!/usr/bin/env bash
# Publie le site sur GitHub Pages : https://enovatic.github.io/rustui/
#   tools/site/publish.sh [--built]   (--built : publie target/pages tel quel)
# Le site construit va seul sur la branche gh-pages, sans historique.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/pages/rustui
remote=$(git remote get-url origin) name=$(git config user.name) email=$(git config user.email)
[ "${1:-}" = --built ] || RUSTUI_BASE=/rustui SITE_OUT=$out tools/site/build.sh
touch $out/.nojekyll
cd $out
rm -rf .git
git init -q -b gh-pages
git config user.name "$name"
git config user.email "$email"
git config core.autocrlf false
git add -A
git commit -q -m "Publish the site"
git push -q --force "$remote" gh-pages
rm -rf .git
