// Construit crates/rustui-mcp/data/registry.json : composants, exemples, sources Rust et statut de verification.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const ROOT = resolve(import.meta.dirname, "../..");
const read = (p) => readFileSync(join(ROOT, p), "utf8").replace(/\r\n/g, "\n");
const { ported, missing } = JSON.parse(read("crates/rustui-examples/manifest.json"));
const identical = new Set(existsSync(join(ROOT, "target/parity/identical.json")) ? JSON.parse(read("target/parity/identical.json")) : []);

const items = (src) => [...src.matchAll(/(?:^\/\/\/[^\n]*\n)*^#\[component\]\npub fn (\w+)(?:<[^(]*>)?\([\s\S]*?^}\n/gm)].map((m) => [m[1], m[0]]);
const components = [];
const base = "crates/rustui/src";
const files = ["components", "components/file_type", "components/generated", "components/data_grid", "components/data_grid/table", "components/carousel", "components/cascader", "components/color_picker", "components/emoji_picker", "components/filters", "components/event_calendar", "components/gantt", "components/message_scroller", "components/questionnaire", "components/signature_pad", "components/time_picker", "icons"].flatMap((d) => readdirSync(join(ROOT, base, d)).filter((f) => f.endsWith(".rs") && f !== "lucide.rs").sort((a, b) => (b === "mod.rs") - (a === "mod.rs")).map((f) => `${base}/${d}/${f}`));
files.push(...["container", "roots", "axis", "bar", "curve", "sector", "polar", "tooltip", "legend"].map((f) => `${base}/chart/${f}.rs`));
// Parametre d'un composant : commentaire, options `#[prop(…)]`, nom et type.
const TYPE = /(?:[^,<>()]|\([^()]*\)|->|<(?:[^<>]|->|<(?:[^<>]|->|<[^<>]*>)*>)*>)+/.source;
const PARAM = new RegExp(`((?:[ \\t]*///[^\\n]*\\n)*)[ \\t]*(?:#\\[prop\\((.*?)\\)\\]\\s*)?(?:r#)?\\b(\\w+): (${TYPE}),?`, "gs");
const enums = {};
const overlay = readdirSync(join(ROOT, base, "overlay")).map((f) => `${base}/overlay/${f}`);
for (const file of [...files, ...overlay]) for (const m of read(file).matchAll(/^pub enum (\w+) \{\n([\s\S]*?)^}/gm)) enums[m[1]] = [...m[2].matchAll(/^    (\w+)(?:\([^)]*\))?,$/gm)].map((x) => x[1]);
for (const file of files) {
  for (const [name, source] of items(read(file))) {
    // La documentation peut contenir du code : la signature commence apres `#[component]`.
    const code = source.slice(source.search(/^#\[component\]/m));
    const sig = code.slice(code.indexOf("("), code.search(/\) -> (?:impl|AnyView|Option)/));
    const props = [...sig.matchAll(PARAM)].map(([, doc, options = "", name, type]) => {
      const about = doc.split("\n").map((l) => l.trim().replace(/^\/\/\/ ?/, "")).join(" ").trim();
      const en = Object.keys(enums).find((e) => new RegExp(`\\b${e}\\b`).test(type));
      const preset = options.match(/default = (.*)$/s)?.[1].trim();
      return { name, type, ...(about ? { doc: about } : {}), ...(preset ? { default: preset } : {}), ...(en ? { values: enums[en].map((v) => `${en}::${v}`) } : {}) };
    });
    components.push({ name, file, props, source });
  }
}
// Pieces declarees par macro : `Nom, balise, "data-slot", ...`.
const parts = read(`${base}/components/data.rs`);
for (const [line, name, tag, slot] of parts.slice(parts.indexOf("\ntimeline_parts! {")).matchAll(/^    (\w+), (\w+), "([\w-]+)", .*;$/gm))
  components.push({ name, file: `${base}/components/data.rs`, props: [{ name: "class", type: "MaybeProp<String>" }, { name: "render", type: "Option<As>" }, { name: "children", type: "Option<Children>" }], source: `// <${tag} data-slot="${slot}">, declare dans timeline_parts!\n${line.trim()}` });
// L'envoi de fichiers n'a pas de composant : une fonction, ses reglages en guise de props.
const upload = `${base}/components/file_upload.rs`;
components.push({ name: "use_file_upload", file: upload, source: "", props: [...read(upload).match(/^pub struct FileUploadOptions \{\n([\s\S]*?)^\}/m)[1].matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *pub (\w+): (.*),$/gm)].map(([, doc, name, type]) => ({ name, type, ...(doc ? { doc: doc.split("\n").map((l) => l.trim().replace(/^\/\/\/ ?/, "")).join(" ").trim() } : {}) })) });
// Les emojis se chargent et se cherchent aussi sans le selecteur.
const emojis = `${base}/components/emoji_picker/data.rs`;
components.push({ name: "use_emoji_picker_data", file: emojis, source: "", props: [...read(emojis).match(/^pub struct EmojiPickerDataOptions \{\n([\s\S]*?)^\}/m)[1].matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *pub (\w+): (.*),$/gm)].map(([, doc, name, type]) => ({ name, type, ...(doc ? { doc: doc.split("\n").map((l) => l.trim().replace(/^\/\/\/ ?/, "")).join(" ").trim() } : {}) })) });
// L'arborescence s'appuie sur une fonction qui tient son etat, decrite de la meme facon.
const treeFile = `${base}/components/tree.rs`;
components.push({ name: "use_tree", file: treeFile, source: "", props: [...read(treeFile).match(/^pub struct TreeOptions<T: 'static> \{\n([\s\S]*?)^\}/m)[1].matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *pub (\w+): (.*),$/gm)].map(([, doc, name, type]) => ({ name, type, ...(doc ? { doc: doc.split("\n").map((l) => l.trim().replace(/^\/\/\/ ?/, "")).join(" ").trim() } : {}) })) });
// La conversation defilante se lit et se commande par trois fonctions, sans reglage.
const scroller = `${base}/components/message_scroller/mod.rs`;
for (const [, doc, code, name] of read(scroller).matchAll(/((?:^\/\/\/[^\n]*\n)+)^(pub fn (use_message_\w+)\(\)[^{]*) \{/gm))
  components.push({ name, file: scroller, source: `${doc}${code};`, props: [] });
const sources = {};
for (const f of readdirSync(join(ROOT, "crates/rustui-examples/src/generated"))) if (f !== "mod.rs") for (const [n, s] of items(read(`crates/rustui-examples/src/generated/${f}`))) sources[n] = s;
const usedBy = {};
const known = new Set(components.map((c) => c.name));
const examples = ported.map((e) => {
  const { component, manual, ...rest } = e;
  const written = manual && read(`crates/rustui-examples/src/manual/${e.id.replaceAll("-", "_")}.rs`);
  // Le manifeste ne connait que les composants traduits : un exemple ecrit a la main est relu.
  const uses = manual ? [...new Set([...e.uses, ...[...written.matchAll(/<([A-Z]\w+)|\b(use_file_upload|use_emoji_picker_data|use_tree|use_message_\w+)\(/g)].map((m) => m[1] ?? m[2]).filter((name) => known.has(name))])].sort() : e.uses;
  for (const u of uses) (usedBy[u] ??= []).push(e.id);
  if (manual) return { ...rest, uses, dom_identical: identical.has(e.id), source: written };
  const code = sources[component];
  if (!code) throw new Error(`source absente: ${component}`);
  return { ...rest, dom_identical: identical.has(e.id), source: `use leptos::prelude::*;\nuse rustui::*;\n${code.includes("lucide::") ? "use rustui::icons::lucide;\n" : ""}\n${code}` };
});
// Types dont l'appelant du calendrier a besoin : declarations publiques, puis signatures de `Date`.
const calendar = components.find((c) => c.name === "Calendar");
const types = (src) => [...src.matchAll(/(?:^\/\/\/[^\n]*\n)*(?:^#\[derive[^\n]*\n)?^pub (?:struct|enum|trait) \w+[^;{]*(?:;|\{\n[\s\S]*?^\})/gm)].map((m) => m[0].replace(/^#\[derive[^\n]*\n/m, ""));
const signatures = [...read(`${base}/date/mod.rs`).matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *(pub (?:const |async )?fn [^{]*?) \{/gm)].map((m) => `${m[1]}${m[2].trimEnd()};`);
calendar.source = [types(read(calendar.file)).join("\n\n"), "// --- module rustui::date", types(read(`${base}/date/mod.rs`)).join("\n\n"), signatures.join("\n"), "// --- composant", calendar.source].join("\n\n");
// Le selecteur de dates : valeur, textes, etat et fonctions publiques.
const selector = components.find((c) => c.name === "DateSelector");
const selectorSource = read(selector.file);
selector.source = [types(selectorSource).join("\n\n"), selectorSource.match(/^pub const DEFAULT_DATE_SELECTOR_I18N[\s\S]*?^};/m)[0], [...selectorSource.matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *(pub (?:const |async )?fn [a-z][^{]*?) \{/gm)].map((m) => `${m[1]}${m[2]};`).join("\n"), "// --- composant", selector.source].join("\n\n");
// Le bloc de code : lignes, options de coloration, et fonctions qui les produisent.
const codeBlock = components.find((c) => c.name === "CodeBlock");
const engine = "crates/rustui-highlight/src";
const functions = ["highlight", "line", "ansi", "patch", "markdown"].flatMap((f) => [...read(`${engine}/${f}.rs`).matchAll(/((?:^\/\/\/[^\n]*\n)*)^(pub fn [^{]*?) \{/gm)].map((m) => `${m[1]}${m[2].trimEnd()};`));
const hooks = read(`${base}/components/code_block_controls.rs`);
codeBlock.source = [types(read(codeBlock.file)).join("\n\n"), "// --- lignes et coloration", ...["line", "highlight", "patch", "markdown"].map((f) => types(read(`${engine}/${f}.rs`)).join("\n\n")), functions.join("\n"), "// --- acces au bloc depuis un composant place dedans", types(hooks).join("\n\n"), [...hooks.matchAll(/((?:^\/\/\/[^\n]*\n)*)^(pub fn use_[^{]*?) \{/gm)].map((m) => `${m[1]}${m[2]};`).join("\n"), "// --- composant", codeBlock.source].join("\n\n");
// Le tableau de donnees : moteur, colonnes, textes et reglages publics.
const grid = components.find((c) => c.name === "DataGrid");
const methods = (path) => [...read(path).matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *(pub (?:const |async )?fn [a-z][^{]*?) \{/gm)].map((m) => `${m[1]}${m[2].trimEnd()};`);
const engineFiles = ["mod", "column", "value"].map((f) => `${base}/table/${f}.rs`);
grid.source = [types(read(grid.file)).join("\n\n"), types(read(`${base}/components/data_grid/i18n.rs`)).join("\n\n"), "// --- moteur : DataTable, DataColumn, lignes et valeurs", ...engineFiles.flatMap((f) => [types(read(f)).join("\n\n"), methods(f).join("\n")]), "// --- composant", grid.source].join("\n\n");
// Les tableaux dont on deplace les lignes ou les colonnes : evenements, regles de survol et de placement.
const rows = components.find((c) => c.name === "DataGridTableDndRows");
const drag = read(`${base}/drag.rs`);
rows.source = [types(drag).join("\n\n"), drag.match(/((?:^\/\/\/[^\n]*\n)*)^(pub fn array_move[^{]*?) \{/m).slice(1).join("") + ";", "// --- composant", rows.source].join("\n\n");
// Le tableau virtuel : alignement demande au defilement.
const windowed = components.find((c) => c.name === "DataGridTableVirtual");
windowed.source = [types(read(`${base}/virtualize.rs`)).join("\n\n"), "// --- composant", windowed.source].join("\n\n");
// La selection de cellules : evenements, reponses attendues, api, et lecture des cellules du moteur.
const apis = (path) => {
  const src = read(path), open = new Set([...src.matchAll(/^pub (?:struct|enum) (\w+)/gm)].map((m) => m[1]));
  const own = [...src.matchAll(/^impl((?:<[^\n]*?>)? (\w+)(?:<[^\n]*?>)?) \{\n([\s\S]*?)^\}/gm)].filter((m) => open.has(m[2])).map(([, head, , body]) => [head, [...body.matchAll(/((?:^ *\/\/\/[^\n]*\n)*)^ *(pub (?:const |async )?fn [a-z][^{]*?) \{/gm)].map((m) => `${m[1]}    ${m[2].trimEnd()};`)]);
  const free = [...src.matchAll(/((?:^\/\/\/[^\n]*\n)*)^(pub (?:const |async )?fn [a-z][^{]*?) \{/gm)].map((m) => `${m[1]}${m[2].trimEnd()};`);
  return [...own.filter(([, list]) => list.length).map(([name, list]) => `impl${name} {\n${list.join("\n")}\n}`), ...free].join("\n\n");
};
const cells = components.find((c) => c.name === "DataGridCellSelection");
cells.source = [types(read(cells.file)).join("\n\n"), apis(cells.file), types(read(`${base}/table/cells.rs`)).join("\n\n"), apis(`${base}/table/cells.rs`), apis(`${base}/components/data_grid/sheet/clipboard.rs`), "// --- composant", cells.source].join("\n\n");
// Les graphiques : donnees, series, reglages des axes, des points et des formes.
const chart = components.find((c) => c.name === "ChartContainer");
const drawn = ["value", "container", "surface", "layout", "paint", "path", "roots", "polar", "sector", "tooltip", "motion"].map((f) => `${base}/chart/${f}.rs`);
const rows_macro = read(`${base}/chart/value.rs`).match(/(?:^\/\/\/[^\n]*\n)+(?=#\[macro_export\])/m)[0];
chart.source = [...drawn.flatMap((f) => [types(read(f)).join("\n\n"), apis(f)]), `${rows_macro}macro_rules! chart_rows { … }`, "// --- composant", chart.source].filter(Boolean).join("\n\n").replace(/^ *pub\(crate\) .*\n/gm, "")
  // Les attributs usuels viennent d'une macro.
  .replace("impl ChartPaint {\n    pub fn new() -> Self;", (head) => `${head}\n    // Un texte ou un nombre : ${[...read(`${base}/chart/paint.rs`).matchAll(/^ {8}(\w+) = "[\w-]+": Text,/gm)].map((m) => `${m[1]}(…)`).join(", ")}`);
// Les familles rangees dans leur dossier : types, constantes et fonctions des modules que `mod.rs` reexporte.
for (const [name, dir] of [["Carousel", "carousel"], ["Cascader", "cascader"], ["ColorPicker", "color_picker"], ["EmojiPicker", "emoji_picker"], ["EventCalendar", "event_calendar"], ["Filters", "filters"], ["Gantt", "gantt"], ["MessageScroller", "message_scroller"], ["Questionnaire", "questionnaire"], ["SignaturePad", "signature_pad"], ["TimePicker", "time_picker"]]) {
  const root = components.find((c) => c.name === name);
  const entry = read(root.file);
  const shared = [...entry.matchAll(/^pub use (\w+)::(\*|\{[^}]*\});/gm)].map(([, module, list]) => [`${base}/components/${dir}/${module}.rs`, list === "*" ? null : new Set(list.match(/\w+/g))]);
  const blocks = [[root.file, null], ...shared].flatMap(([path, allowed]) => {
    const consts = [...read(path).matchAll(/(?:^\/\/\/[^\n]*\n)*^pub (?:const \w+[^=]*|type \w+[^;]*)/gm)].map((m) => `${m[0].trimEnd()};`);
    const named = (block) => !allowed || allowed.has(block.match(/^(?:pub (?:const |async )?(?:struct|enum|trait|fn|const|type)|impl(?:<.*?>)?) (\w+)/m)?.[1]);
    return [...types(read(path)), ...consts, ...apis(path).split("\n\n")].filter((block) => block && named(block));
  });
  root.source = [...blocks, "// --- composant", root.source].join("\n\n").replace(/(?:^ *\/\/\/[^\n]*\n)*^ *pub\((?:crate|super|in [^)]*)\) .*\n/gm, "");
}
// Les dates et les evenements du planning, partages par les composants qui en affichent.
const planned = [`${base}/schedule.rs`, ...["mod", "zone", "locale"].map((f) => `${base}/date/${f}.rs`)].flatMap((f) => [types(read(f)).join("\n\n"), apis(f)]);
for (const name of ["EventCalendar", "Gantt"]) { const root = components.find((c) => c.name === name); root.source = [...planned.map((t) => t.replace(/(?:^ *\/\/\/[^\n]*\n)*^ *pub\((?:crate|super|in [^)]*)\) .*\n/gm, "")), root.source].filter(Boolean).join("\n\n"); }
// Le tri par glisser-deposer et l'envoi de fichiers : types et fonctions a cote.
for (const [name, files] of [["Sortable", [`${base}/components/sortable.rs`]], ["Kanban", [`${base}/components/kanban.rs`]], ["SidebarProvider", [`${base}/components/sidebar.rs`]], ["PhoneInput", [`${base}/components/phone_input.rs`, `${base}/phone/mod.rs`]], ["use_file_upload", [upload]], ["use_emoji_picker_data", [emojis, `${base}/components/emoji_picker/search.rs`]], ["use_tree", [treeFile]]]) {
  const root = components.find((c) => c.name === name);
  root.source = [...files.flatMap((f) => [types(read(f)).join("\n\n"), ...[...read(f).matchAll(/(?:^\/\/\/[^\n]*\n)*^pub type [^;]*;/gm)].map((m) => m[0]), apis(f)]), root.source && "// --- composant", root.source].filter(Boolean).join("\n\n");
}
// Les notifications : message, cle et gestionnaire.
const stack = components.find((c) => c.name === "ToastStack");
stack.source = [types(read(stack.file)).join("\n\n"), apis(stack.file), "// --- composant", stack.source].join("\n\n");
for (const c of components) c.examples = (usedBy[c.name] ?? []).slice(0, 8);
// Documentation anglaise des proprietes : une ligne par texte, francais puis anglais, separes par une tabulation.
const english = new Map(read("tools/codegen/docs.en.txt").split("\n").filter(Boolean).map((l) => l.split("\t")));
const untranslated = new Set();
for (const c of components) for (const p of c.props) if (p.doc) { if (english.has(p.doc)) p.doc_en = english.get(p.doc); else untranslated.add(p.doc); }
if (untranslated.size) { console.error(`sans traduction dans tools/codegen/docs.en.txt :\n${[...untranslated].join("\n")}`); process.exit(1); }
// Role de chaque composant en anglais : `## Nom` puis le texte. Les extraits de code restent ceux du commentaire Rust.
const roles = new Map(read("tools/codegen/roles.en.txt").split(/^## /m).filter(Boolean).map((block) => { const [name, ...text] = block.split("\n"); return [name.trim(), text.join("\n").trim()]; }));
const comment = (c) => { const own = c.source.split("// --- composant").at(-1).trimStart().split("\n"), end = own.findIndex((l) => !l.startsWith("///")); return own.slice(0, end < 0 ? own.length : end).map((l) => l.slice(3).trimStart()).join("\n"); };
const sameRole = new Map();
for (const c of components) if (comment(c)) sameRole.set(comment(c), sameRole.get(comment(c)) ?? roles.get(c.name));
const silent = [];
for (const c of components) {
  const doc = comment(c);
  if (!doc) continue;
  const role = roles.get(c.name) ?? sameRole.get(doc);
  if (role) c.doc_en = [role, ...(doc.match(/^```[\s\S]*?^```/gm) ?? []).map((code) => code.replace(/^```ignore/, "```").replace(/^# .*\n/gm, ""))].join("\n\n"); else silent.push(c.name);
}
if (silent.length) { console.error(`sans role anglais dans tools/codegen/roles.en.txt : ${silent.join(", ")}`); process.exit(1); }
// Les tableaux de bord : leur premiere ligne les decrit.
const screens = "crates/rustui-dashboards/src";
const dashboards = readdirSync(join(ROOT, screens, "en")).filter((f) => f !== "mod.rs").map((f) => {
  const en = read(`${screens}/en/${f}`);
  const uses = [...new Set([...en.matchAll(/<([A-Z]\w+)/g)].map((m) => m[1]).filter((name) => known.has(name)))].sort();
  return { name: f.replace(".rs", ""), about: en.match(/^\/\/! (.*)$/m)[1], uses, en, fr: read(`${screens}/fr/${f}`) };
});
mkdirSync(join(ROOT, "crates/rustui-mcp/data"), { recursive: true });
writeFileSync(join(ROOT, "crates/rustui-mcp/data/registry.json"), JSON.stringify({ components, examples, missing, dashboards }));
console.log(`${components.length} composants, ${examples.length} exemples (${examples.filter((e) => e.dom_identical).length} verifies), ${missing.length} a porter`);
