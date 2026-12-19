// Genere crates/rustui/src/icons/lucide.rs a partir du rendu reel de lucide-react (ISC).
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
const require = createRequire(new URL("../../.tools/oracle/package.json", import.meta.url));
const { renderToStaticMarkup } = require("react-dom/server");
const { createElement } = require("react");
const L = require("lucide-react");
const snake = (s) => s.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase();
const byBody = new Map();
const lines = [];
const seen = new Set();
for (const name of Object.keys(L).filter((k) => /^[A-Z].*Icon$/.test(k) && k !== "LucideIcon").sort()) {
  let html;
  try { html = renderToStaticMarkup(createElement(L[name])); } catch { continue; }
  const m = /^<svg[^>]* class="([^"]*)"[^>]*>(.*)<\/svg>$/s.exec(html);
  const id = snake(name);
  if (!m || seen.has(id)) continue;
  seen.add(id);
  const key = m[1] + m[2];
  if (byBody.has(key)) lines.push(`pub const ${id}: IconData = ${byBody.get(key)};`);
  else {
    byBody.set(key, id);
    lines.push(`pub const ${id}: IconData = IconData::new(r#"${m[1]}"#, r#"${m[2]}"#);`);
  }
}
const out = new URL("../../crates/rustui/src/icons/", import.meta.url);
mkdirSync(out, { recursive: true });
writeFileSync(new URL("lucide.rs", out), `// @generated par tools/codegen/lucide.mjs depuis lucide-react 1.17.0 (ISC). Ne pas modifier.
//! Icônes Lucide. Seules celles que l'application référence sont conservées à la compilation.
use super::IconData;

${lines.join("\n")}
`);
console.log(lines.length, "icones,", byBody.size, "dessins");
