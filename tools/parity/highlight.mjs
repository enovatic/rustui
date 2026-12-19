// Compare la coloration de crates/rustui-highlight a celle de code-block-highlight.tsx (shiki).
//   .tools/node/node.exe tools/parity/highlight.mjs                 les extraits de tests/samples.txt
//   .tools/node/node.exe tools/parity/highlight.mjs <liste>         un fichier de lignes "langage<TAB>chemin"
// La reference tourne dans le Chrome du banc : le V8 de Node 24 perd des correspondances dans les groupes (?i:...).
//   --strict compare au shiki d'origine. Sinon son pre-filtre est coupe : celui de la 4.6.1 ecarte a tort des
//   expressions qui conviennent, ce qui change la couleur de quelques mots en C++ et en Bash.
//   --write met a jour tests/expected.txt, --details N montre N ecarts par langage
import { spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { build } from "esbuild";
const ROOT = resolve(import.meta.dirname, "../..");
const WORK = join(ROOT, "target/parity/highlight");
mkdirSync(WORK, { recursive: true });
const args = process.argv.slice(2);
const details = args.includes("--details") ? Number(args[args.indexOf("--details") + 1]) : 1;
const list = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--details");

const bundle = join(WORK, "highlight.mjs");
await build({
  entryPoints: [join(ROOT, ".tools/upstream/reui/registry-reui/bases/base/reui/code-block/code-block-highlight.tsx")],
  outfile: bundle, bundle: true, format: "esm", platform: "browser", define: { "process.env.NODE_ENV": '"production"' },
  nodePaths: [join(ROOT, ".tools/oracle/node_modules")], logLevel: "error",
  plugins: [{
    name: "sans-pre-filtre",
    setup(b) {
      if (!args.includes("--strict")) b.onLoad({ filter: /engine-javascript.dist.scanner-.*\.mjs$/ }, (a) => ({ contents: readFileSync(a.path, "utf8").replace(/this\.usePrefilter = [^;]+;/, "this.usePrefilter = false;") }));
    },
  }],
});
const server = createServer((req, res) => {
  const script = req.url === "/h.mjs";
  res.writeHead(200, { "content-type": script ? "text/javascript" : "text/html; charset=utf-8" }).end(script ? readFileSync(bundle) : "<!doctype html>");
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const tab = await (await fetch(`http://127.0.0.1:9222/json/new?http://127.0.0.1:${server.address().port}/`, { method: "PUT" })).json();
const socket = new WebSocket(tab.webSocketDebuggerUrl);
await new Promise((ok) => (socket.onopen = ok));
const pending = new Map();
socket.onmessage = (event) => { const message = JSON.parse(event.data); pending.get(message.id)?.(message); };
const evaluate = async (expression) => {
  const id = pending.size + 1;
  const { result } = await new Promise((ok) => { pending.set(id, ok); socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } })); });
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text);
  return result.result.value;
};
await evaluate(`new Promise((ok) => document.readyState === "complete" ? ok() : addEventListener("load", ok)).then(() => import("/h.mjs")).then((h) => { window.h = h; })`);
const resetCodeBlockHighlighter = () => evaluate("h.resetCodeBlockHighlighter()");
const highlightCode = (code, options) => evaluate(`h.highlightCode(${JSON.stringify(code)}, ${JSON.stringify(options)})`);

let entries;
if (list) entries = readFileSync(list, "utf8").split("\n").filter(Boolean).map((l) => l.split("\t"));
else {
  const samples = readFileSync(join(ROOT, "crates/rustui-highlight/tests/samples.txt"), "utf8").replace(/\r/g, "");
  entries = samples.split(/^=== /m).slice(1).map((part) => {
    const at = part.indexOf("\n"), language = part.slice(0, at), file = join(WORK, `sample.${language}`);
    writeFileSync(file, part.slice(at + 1).replace(/\n$/, ""));
    return [language, file];
  });
}
const rust = spawnSync("cargo", ["run", "-q", "--release", "-p", "rustui-highlight", "--example", "tokens"], {
  cwd: ROOT, input: entries.map((e) => e.join("\t")).join("\n"), encoding: "utf8", maxBuffer: 1 << 30, stdio: ["pipe", "pipe", "inherit"],
});
if (rust.status !== 0) throw new Error(`cargo: ${rust.status}`);
const ours = new Map();
let current;
for (const line of rust.stdout.split("\n")) {
  const m = line.match(/^# (\S+)\t(.+)\t(\d+)$/);
  if (m) ours.set(m[2], (current = { ms: Number(m[3]), lines: [] }));
  else current?.lines.push(line);
}
const totals = {};
let previous;
const expected = [];
for (const [language, file] of entries) {
  const code = readFileSync(file, "utf8");
  // Dans shiki, un langage deja charge colore aussi les blocs inclus dans un autre : chacun part ici de zero.
  if (language !== previous) await resetCodeBlockHighlighter();
  previous = language;
  const start = performance.now();
  const theirs = (await highlightCode(code, { language })).map((l) => l.tokens.map((t) => [t.content, t.color ?? "", t.colorDark ?? ""].join("\x01")).join("\x02"));
  const total = (totals[language] ??= { files: 0, lines: 0, wrong: 0, bad: 0, shown: 0, js: 0, rust: 0 });
  total.js += performance.now() - start;
  const mine = ours.get(file);
  total.rust += mine.ms;
  total.files++;
  total.lines += theirs.length;
  let wrong = 0;
  theirs.forEach((want, i) => {
    if (want === mine.lines[i]) return;
    wrong++;
    if (total.shown++ >= details) return;
    const show = (s) => (s ?? "").split("\x02").map((t) => { const [c, l] = t.split("\x01"); return `${JSON.stringify(c)}${l}`; }).join(" ");
    console.log(`${language} ${file}:${i + 1}\n  shiki ${show(want)}\n  rust  ${show(mine.lines[i])}`);
  });
  total.wrong += wrong;
  if (wrong) total.bad++;
  expected.push(`=== ${language}`, ...theirs);
}
for (const [language, t] of Object.entries(totals)) console.log(`${language.padEnd(11)} fichiers ${t.files - t.bad}/${t.files}  lignes ${t.lines - t.wrong}/${t.lines}  shiki ${Math.round(t.js)} ms  rust ${t.rust} ms`);
if (args.includes("--write")) writeFileSync(join(ROOT, "crates/rustui-highlight/tests/expected.txt"), expected.join("\n") + "\n");
await fetch(`http://127.0.0.1:9222/json/close/${tab.id}`);
process.exit(0);
