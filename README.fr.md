# RustUI

Composants d'interface et tableaux de bord prêts à l'emploi pour [Leptos](https://leptos.dev), en Rust. [English version](README.md)

Les composants sont portés depuis les composants MIT de [ReUI](https://github.com/keenthemes/reui) et shadcn/ui. Les tableaux de bord sont originaux. Projet indépendant, sans lien avec Keenthemes ; les blocks, icônes et modèles Pro de ReUI ne sont ni copiés ni imités.

| Dossier | Contenu |
| --- | --- |
| `crates/rustui` | La bibliothèque et ses huit styles |
| `crates/rustui-dashboards` | Cinq tableaux de bord, en anglais (`en/`) et en français (`fr/`, généré) |
| `crates/rustui-examples` | Les exemples traduits depuis React |
| `crates/rustui-mcp` | Le serveur MCP (stdio) |
| `crates/rustui-site` | Le site, construit avec la bibliothèque |
| `tools/codegen` | Génération du code à partir du dépôt d'origine, et traductions |
| `tools/parity` | Comparaison avec l'original : DOM, pixels, comportement |
| `LICENSES` | Licences à joindre à toute redistribution |

## Utiliser

Site : https://enovatic.github.io/rustui/fr/

```sh
git clone https://github.com/enovatic/rustui                           # à côté de votre projet
cargo install --git https://github.com/enovatic/rustui rustui-mcp  # serveur MCP, pour les assistants de code
```

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
rustui = { path = "../rustui/crates/rustui", features = ["csr"] }
```

## Site

```sh
tools/site/build.sh                                                # écrit target/site
cargo run -p rustui-site --features ssr -- serve target/site 4300  # http://localhost:4300
```

`target/site` est un dossier statique, à publier à la racine d'un domaine. Pour un sous-dossier, définir `RUSTUI_BASE` ; `tools/site/publish.sh` s'en charge et publie sur GitHub Pages. L'anglais est à la racine, le français sous `/fr/`. Les portraits de certains exemples viennent d'Unsplash, comme dans l'original.

## Tableaux de bord

Ne modifier que `crates/rustui-dashboards/src/en`. Ajouter les nouveaux textes à `tools/codegen/dashboards.fr.txt`, puis lancer `node tools/codegen/dashboards.mjs` : il écrit les fichiers français et s'arrête si un texte manque. `tools/site/shots.js` et `shots.py` refont les captures du site.

## Comparaison avec l'original

```sh
tools/parity/run.sh                                             # DOM
tools/parity/behavior.sh > target/parity/behavior.log           # réactions aux clics et au clavier
node tools/parity/overlay.mjs > target/parity/overlay.log       # menus et fenêtres
node tools/parity/visual.mjs > target/parity/visual.log         # pixels
node tools/parity/gesture.mjs > target/parity/gesture-tout.log  # glisser, saisie, défilement, notifications
node tools/parity/summary.mjs                                   # bilan
```

`behavior.sh`, `overlay.mjs`, `visual.mjs` et `gesture.mjs` pilotent le Chrome lancé par `.tools/rea-browser.ps1`. `summary.mjs` lit leurs journaux et refuse tout écart de `overlay.mjs` qui n'est pas expliqué dans `tools/parity/divergences.json`.
