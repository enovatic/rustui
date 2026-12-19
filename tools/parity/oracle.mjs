// Reference : rend les exemples React d'origine en HTML statique.
// Usage : node oracle.mjs [filtre-regex]   -> out/react.json, out/cn-corpus.json
import { build } from "esbuild";
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { FROZEN_CLOCK } from "./clock.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const UP = join(ROOT, ".tools/upstream/reui");
const MODULES = join(ROOT, ".tools/oracle/node_modules");
const OUT = join(ROOT, "target/parity");
mkdirSync(OUT, { recursive: true });

const browser = process.argv.includes("--browser"); // paquet pour behavior.mjs au lieu du HTML statique
const filter = new RegExp(process.argv.slice(2).find((a) => !a.startsWith("--")) ?? ".");
const base = join(UP, "registry-reui/bases/base/components");
const files = readdirSync(base)
  .filter((d) => statSync(join(base, d)).isDirectory())
  .flatMap((d) => readdirSync(join(base, d)).filter((f) => /^c-.*\.tsx$/.test(f)).map((f) => join(base, d, f)))
  .filter((f) => filter.test(f.replace(/.*[\\/](c-.*)\.tsx$/, "$1")));
// Cas propres aux bancs, pour des usages qu'aucun exemple d'origine ne couvre.
if (browser) files.push(...readdirSync(join(import.meta.dirname, "fixtures")).map((f) => join(import.meta.dirname, "fixtures", f)));

const slash = (p) => p.replaceAll("\\", "/");
const entry = files
  .map((f) => `export { default as ${f.replace(/.*[\\/]([cx]-.*)\.tsx$/, "$1").replaceAll("-", "_")} } from ${JSON.stringify(slash(f))};`)
  .join("\n") + `\nexport { renderToString } from "react-dom/server"; export { createElement } from "react"; export { corpus } from "cn";`;

const resolveFile = (p) =>
  [p, `${p}.tsx`, `${p}.ts`, `${p}/index.tsx`, `${p}/index.ts`].find((c) => existsSync(c) && statSync(c).isFile());

const upstream = {
  name: "upstream",
  setup(b) {
    b.onResolve({ filter: /^@\/app\/\(create\)\/components\/icon-placeholder$/ }, () => ({ path: "icon", namespace: "stub" }));
    b.onResolve({ filter: /^cn$/ }, (a) => (a.namespace === "stub" ? undefined : { path: "cn", namespace: "stub" }));
    b.onResolve({ filter: /^@\// }, (a) => ({ path: resolveFile(join(UP, a.path.slice(2))) ?? a.path }));
    // L'original cree une reference vers le bouton du jour sans la lui donner : le focus ne suit pas les fleches et
    // Entree choisit un autre jour que celui mis en avant. Les bancs reparent cette ligne, et elle seule (voir divergences.json).
    b.onLoad({ filter: /bases[\\/]base[\\/]ui[\\/]calendar\.tsx$/ }, (a) => {
      const source = readFileSync(a.path, "utf8").replaceAll("\r", ""), fixed = source.replace('<Button\n      variant="ghost"', '<Button\n      ref={ref}\n      variant="ghost"');
      if (fixed === source) throw new Error("calendar.tsx a change : revoir la reparation du focus");
      return { contents: fixed, loader: "tsx" };
    });
    // Deux exemples tirent leurs montants au hasard a chaque chargement. Les bancs leur donnent la suite fixe du portage.
    b.onLoad({ filter: /c-data-grid-(27|28)\.tsx$/ }, (a) => {
      const row = a.path.includes("-27") ? "i" : "index";
      return { contents: readFileSync(a.path, "utf8").replaceAll("Math.random()", `((${row} * 7919 % 10007) / 10007)`), loader: "tsx" };
    });
    b.onLoad({ filter: /^icon$/, namespace: "stub" }, () => ({
      resolveDir: MODULES, loader: "jsx",
      // Le CLI shadcn remplace IconPlaceholder par l'icone elle-meme : on fait pareil avec lucide.
      contents: `import * as L from "lucide-react"; import { createElement } from "react";
        export function IconPlaceholder({ lucide, tabler, hugeicons, phosphor, remixicon, ...p }) {
          const I = L[lucide]; return I ? createElement(I, p) : null; }`,
    }));
    b.onLoad({ filter: /^cn$/, namespace: "stub" }, () => ({
      resolveDir: MODULES, loader: "js",
      contents: `import { cn as real, clsx, twMerge, twJoin } from ${JSON.stringify(slash(join(MODULES, "cn/dist/index.js")))};
        export const corpus = new Map();
        export const cn = (...a) => { const r = real(...a); corpus.set(clsx(...a), r); return r; };
        export { clsx, twMerge, twJoin };`,
    }));
  },
};

if (browser) {
  const mount = `${entry.replace(/\nexport \{ renderToString[^]*/, "")}`;
  const names = files.map((f) => f.replace(/.*[\\/]([cx]-.*)\.tsx$/, "$1"));
  await build({
    stdin: { resolveDir: MODULES, loader: "js", contents: `${mount.replaceAll("export { default as", "import { default as")}
import { createRoot } from "react-dom/client"; import { createElement, Fragment } from "react";
import { Toaster } from "@/registry/bases/base/ui/sonner";
const examples = { ${names.map((n) => `"${n}": ${n.replaceAll("-", "_")}`).join(", ")} };
export function mount(id) { const el = document.createElement("div"); el.style.display = "contents"; document.body.append(el); const example = createElement(examples[id]);
  // Le site de ReUI pose ce composant a la racine ; les bancs le demandent pour les exemples qui envoient des notifications.
  createRoot(el).render(location.search === "?toasts" ? createElement(Fragment, null, example, createElement(Toaster, { position: "top-center" })) : example); }` },
    bundle: true, platform: "browser", format: "esm", outfile: join(OUT, "react.browser.mjs"), jsx: "automatic", logLevel: "error",
    nodePaths: [MODULES], plugins: [upstream], define: { "process.env.NODE_ENV": '"production"' }, loader: { ".css": "empty", ".svg": "dataurl" },
  });
  process.exit();
}

const outfile = join(OUT, "oracle.bundle.mjs");
await build({
  stdin: { contents: entry, resolveDir: MODULES, loader: "js" },
  bundle: true, platform: "node", format: "esm", outfile, jsx: "automatic", logLevel: "error",
  nodePaths: [MODULES], plugins: [upstream], define: { "process.env.NODE_ENV": '"production"' },
  loader: { ".css": "empty", ".svg": "dataurl" },
  banner: { js: 'import { createRequire as __cr } from "node:module"; const require = __cr(import.meta.url);' },
});

(0, eval)(FROZEN_CLOCK);
const { renderToString, createElement, corpus, ...examples } = await import(pathToFileURL(outfile) + `?${Date.now()}`);
const html = {}, errors = {};
console.error = () => {};
// Memes formats de nombres et de dates quel que soit le poste : ceux d'un serveur en-US.
for (const name of ["toLocaleString", "toLocaleDateString", "toLocaleTimeString"]) {
  const text = Date.prototype[name];
  Date.prototype[name] = function (locale, options) { return text.call(this, locale ?? "en-US", options); };
}
const { NumberFormat } = Intl, numberText = Number.prototype.toLocaleString;
Intl.NumberFormat = function (locale, options) { return new NumberFormat(locale ?? "en-US", options); };
Number.prototype.toLocaleString = function (locale, options) { return numberText.call(this, locale ?? "en-US", options); };
for (const [k, C] of Object.entries(examples)) {
  const id = k.replaceAll("_", "-");
  try { html[id] = renderToString(createElement(C)); } catch (e) { errors[id] = String(e.message).slice(0, 200); }
}
writeFileSync(join(OUT, "react.json"), JSON.stringify(html, null, 1));
writeFileSync(join(OUT, "cn-corpus.json"), JSON.stringify([...corpus], null, 0));
console.log(`${Object.keys(html).length} rendus, ${Object.keys(errors).length} erreurs, ${corpus.size} appels cn distincts`);
for (const [k, v] of Object.entries(errors).slice(0, 30)) console.log(k, v);
