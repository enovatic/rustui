# RustUI

Interface components and ready-made dashboards for [Leptos](https://leptos.dev), in Rust. [Version française](README.fr.md)

The components are ported from the MIT components of [ReUI](https://github.com/keenthemes/reui) and shadcn/ui. The dashboards are original. Independent project, not affiliated with Keenthemes; the Pro blocks, icons and templates of ReUI are neither copied nor imitated.

| Folder | Content |
| --- | --- |
| `crates/rustui` | The library and its eight styles |
| `crates/rustui-dashboards` | Five dashboards, in English (`en/`) and French (`fr/`, generated) |
| `crates/rustui-examples` | The examples translated from React |
| `crates/rustui-mcp` | The MCP server (stdio) |
| `crates/rustui-site` | The site, built with the library |
| `tools/codegen` | Code generation from the original repository, and translations |
| `tools/parity` | Comparison with the original: DOM, pixels, behaviour |
| `LICENSES` | Licenses to include in any redistribution |

## Use

Site: https://enovatic.github.io/rustui/

```sh
git clone https://github.com/enovatic/rustui                           # next to your project
cargo install --git https://github.com/enovatic/rustui rustui-mcp  # MCP server, for coding assistants
```

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
rustui = { path = "../rustui/crates/rustui", features = ["csr"] }
```

## Site

```sh
tools/site/build.sh                                                # writes target/site
cargo run -p rustui-site --features ssr -- serve target/site 4300  # http://localhost:4300
```

`target/site` is a static folder, to publish at the root of a domain. For a subfolder, set `RUSTUI_BASE`; `tools/site/publish.sh` does it and publishes to GitHub Pages. English is at the root, French under `/fr/`. The portraits in some examples come from Unsplash, as in the original.

## Dashboards

Only edit `crates/rustui-dashboards/src/en`. Add the new texts to `tools/codegen/dashboards.fr.txt`, then run `node tools/codegen/dashboards.mjs`: it writes the French files and stops if a text is missing. `tools/site/shots.js` and `shots.py` retake the screenshots of the site.

## Comparison with the original

```sh
tools/parity/run.sh                                             # DOM
tools/parity/behavior.sh > target/parity/behavior.log           # reactions to clicks and keys
node tools/parity/overlay.mjs > target/parity/overlay.log       # menus and windows
node tools/parity/visual.mjs > target/parity/visual.log         # pixels
node tools/parity/gesture.mjs > target/parity/gesture-tout.log  # drag, input, scroll, notifications
node tools/parity/summary.mjs                                   # summary
```

`behavior.sh`, `overlay.mjs`, `visual.mjs` and `gesture.mjs` drive the Chrome started by `.tools/rea-browser.ps1`. `summary.mjs` reads their logs and rejects any difference of `overlay.mjs` that is not explained in `tools/parity/divergences.json`.
