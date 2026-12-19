// Ecrit les donnees de crates/rustui-highlight a partir de shiki : grammaires, themes et tables Unicode.
//   .tools/node/node.exe tools/codegen/grammars.mjs
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const ROOT = resolve(import.meta.dirname, "../..");
const MODULES = join(ROOT, ".tools/oracle/node_modules");
const OUT = join(ROOT, "crates/rustui-highlight");
const load = (path) => import(pathToFileURL(join(MODULES, path)));
const str = (s) => JSON.stringify(s).replace(/\\u([0-9a-f]{4})/g, "\\u{$1}");
const ident = (s) => s.toUpperCase().replaceAll(/\W/g, "_");
const version = JSON.parse(readFileSync(join(MODULES, "@shikijs/langs/package.json"), "utf8")).version;
const header = `// @generated par tools/codegen/grammars.mjs depuis shiki ${version} (MIT). Ne pas modifier.\n`;

// La liste et les synonymes sont ceux de code-block-highlight.tsx.
const source = readFileSync(join(ROOT, ".tools/upstream/reui/registry-reui/bases/base/reui/code-block/code-block-highlight.tsx"), "utf8");
const languages = [...source.matchAll(/^  (\w+): \(\) => import\("shiki\/langs\/(\w+)\.mjs"\)/gm)].map(([, name, file]) => ({ name, file }));
const aliases = [...source.match(/LANGUAGE_ALIASES[^{]*\{([\s\S]*?)\n\}/)[1].matchAll(/^  "?([\w+#]+)"?: "(\w+)"/gm)].map(([, from, to]) => [from, to]);

const KEEP = ["name", "scopeName", "contentName", "match", "begin", "end", "while", "include", "patterns", "captures", "beginCaptures", "endCaptures", "whileCaptures", "applyEndPatternLast", "repository", "injections", "balancedBracketSelectors", "unbalancedBracketSelectors"];
const slim = (rule, root = false) => {
  const out = {};
  for (const key of KEEP) {
    const value = rule[key];
    if (value === undefined || (root && key === "name")) continue;
    if (key === "patterns") out[key] = value.map((r) => slim(r));
    else if (key === "repository" || key === "injections" || /aptures$/.test(key)) out[key] = Object.fromEntries(Object.entries(value).filter(([k]) => !k.startsWith("$")).map(([k, r]) => [k, slim(r)]));
    else out[key] = value;
  }
  return out;
};
const grammars = new Map();
for (const language of languages) {
  const all = (await load(`@shikijs/langs/dist/${language.file}.mjs`)).default;
  // Une grammaire qui ne fait que s'injecter dans une autre ne sert pas ici : aucune de nos langues n'est visee.
  language.grammars = [...new Set(all.filter((g) => !g.injectTo).map((g) => g.name))];
  language.main = all.at(-1).name;
  for (const g of all) if (!g.injectTo) grammars.set(g.name, g);
}
rmSync(join(OUT, "grammars"), { recursive: true, force: true });
mkdirSync(join(OUT, "grammars"), { recursive: true });
mkdirSync(join(OUT, "src"), { recursive: true });
let total = 0;
for (const [name, g] of grammars) {
  const text = JSON.stringify(slim(g, true));
  total += text.length;
  writeFileSync(join(OUT, "grammars", `${name}.json`), text);
}
const users = (grammar) => {
  const all = languages.filter((l) => l.grammars.includes(grammar)).map((l) => `feature = ${str(l.name)}`);
  return all.length > 1 ? `any(${all.join(", ")})` : all[0];
};
writeFileSync(join(OUT, "src/languages.rs"), `${header}
pub(crate) struct Language {
    pub name: &'static str,
    /// Portée de la grammaire principale.
    pub scope: &'static str,
    /// Portées et textes des grammaires dont elle a besoin, la sienne comprise.
    pub grammars: &'static [(&'static str, &'static str)],
}

${[...grammars].map(([name]) => `#[cfg(${users(name)})]\nconst ${ident(name)}: &str = include_str!("../grammars/${name}.json");`).join("\n")}

pub(crate) static LANGUAGES: &[Language] = &[
${languages.map((l) => `    #[cfg(feature = ${str(l.name)})]\n    Language {\n        name: ${str(l.name)},\n        scope: ${str(grammars.get(l.main).scopeName)},\n        grammars: &[${l.grammars.map((g) => `(${str(grammars.get(g).scopeName)}, ${ident(g)})`).join(", ")}],\n    },`).join("\n")}
];

pub(crate) static ALIASES: &[(&str, &str)] = &[
${aliases.map(([a, b]) => `    (${str(a)}, ${str(b)}),`).join("\n")}
];
`);

// Themes. Les couleurs sont telles que shiki les rend : hexadecimal en capitales, variables CSS inchangees.
const { normalizeTheme, createCssVariablesTheme } = await load("@shikijs/core/dist/index.mjs");
const STYLE = { italic: 1, bold: 2, underline: 4, strikethrough: 8 };
const themes = [
  (await load("@shikijs/themes/dist/github-light.mjs")).default,
  (await load("@shikijs/themes/dist/github-dark.mjs")).default,
  createCssVariablesTheme({ name: "css-variables", variablePrefix: "--code-", fontStyle: true }),
].map((raw) => normalizeTheme(structuredClone(raw)));
const color = (theme, value) => {
  if (!/^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(value ?? "")) return "None";
  return `Some(${str(theme.colorReplacements?.[value.toLowerCase()] ?? value.toUpperCase())})`;
};
writeFileSync(join(OUT, "src/themes.rs"), `${header}
use crate::{CodeTheme, CodeThemeRule};

${themes.map((t) => `pub static ${ident(t.name)}: CodeTheme = CodeTheme {
    name: ${str(t.name)},
    rules: &[
${t.settings.filter((s) => s.settings).map((s) => {
    let scopes = s.scope === undefined ? [""] : Array.isArray(s.scope) ? s.scope : s.scope.replace(/^,+|,+$/g, "").split(",");
    const fs = typeof s.settings.fontStyle === "string" ? `Some(${s.settings.fontStyle.split(" ").reduce((a, x) => a | (STYLE[x] ?? 0), 0)})` : "None";
    return `        CodeThemeRule {\n            scopes: &[${scopes.map((x) => str(x.trim())).join(", ")}],\n            foreground: ${color(t, s.settings.foreground)},\n            background: ${color(t, s.settings.background)},\n            font_style: ${fs},\n        },`;
  }).join("\n")}
    ],
};`).join("\n\n")}
`);

// Tables Unicode absentes de la bibliotheque standard de Rust.
const ranges = (property) => {
  const test = new RegExp(`^\\p{${property}}$`, "u"), out = [];
  for (let c = 0, start = -1; c <= 0x110000; c++) {
    const is = c < 0x110000 && !(c >= 0xd800 && c < 0xe000) && test.test(String.fromCodePoint(c));
    if (is && start < 0) start = c;
    if (!is && start >= 0) { out.push([start, c - 1]); start = -1; }
  }
  return out;
};
const PROPERTIES = { LETTER: "L", MARK: "M", NUMBER: "N", DIGIT: "Nd", CONNECTOR: "Pc" };
writeFileSync(join(OUT, "src/unicode.rs"), `${header}
//! Plages de caractères par catégorie Unicode, bornes comprises.

${Object.entries(PROPERTIES).map(([name, p]) => `#[rustfmt::skip]\npub static ${name}: &[(u32, u32)] = &[${ranges(p).map(([a, b]) => `(${a}, ${b})`).join(", ")}];`).join("\n\n")}
`);
console.log(`${languages.length} langues, ${grammars.size} grammaires, ${Math.round(total / 1024)} Ko`);
