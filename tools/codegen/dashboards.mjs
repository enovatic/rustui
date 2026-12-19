// Écrit les tableaux de bord français à partir des anglais et du dictionnaire dashboards.fr.txt.
//   node tools/codegen/dashboards.mjs           écrit crates/rustui-dashboards/src/fr/
//   node tools/codegen/dashboards.mjs --list    montre les chaînes encore sans traduction
// Le dictionnaire s'écrit `texte anglais => texte français`. Une section `# nom` ne vaut que pour
// ce fichier, `# *` vaut pour tous. Un texte identique dans les deux langues s'écrit `texte => =`.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";

const base = "crates/rustui-dashboards/src";
const dictionary = new Map();
let section = "*";
for (const line of readFileSync("tools/codegen/dashboards.fr.txt", "utf8").split(/\r?\n/)) {
  if (line.startsWith("# ")) { section = line.slice(2).trim(); continue; }
  if (!line.trim()) continue;
  const [from, to] = line.split(" => ");
  if (to === undefined) throw new Error(`Ligne sans « => » : ${line}`);
  dictionary.set(`${section}\0${from}`, to === "=" ? from : to);
}

// Classes, identifiants, couleurs, attributs SVG : tout ce qui ne se lit pas à l'écran.
const CODE = /^(?:[a-z0-9_:\-[\]().,%/#&>*=!$@{}|+~'\\ ]*|[a-z-]+:[^ ]*|\s*|var\(.*|aria-.*)$/;
const READ = new Set();
const missing = [];
const literal = /\/\/[^\n]*|'(?:\\.|[^\\'])'|"((?:\\[^]|[^"\\])*)"/g;

mkdirSync(`${base}/fr`, { recursive: true });
for (const file of readdirSync(`${base}/en`).filter((f) => f.endsWith(".rs"))) {
  const name = file.slice(0, -3);
  let source = readFileSync(`${base}/en/${file}`, "utf8");
  if (name !== "mod") {
    source = source.replace(literal, (whole, text) => {
      if (text === undefined) return whole;
      const key = [`${name}\0${text}`, `*\0${text}`].find((key) => dictionary.has(key));
      if (key) {
        READ.add(key);
        return `"${dictionary.get(key)}"`;
      }
      if (!CODE.test(text.replace(/\\\n\s*/g, ''))) missing.push(`${name}\t${text}`);
      return whole;
    });
    source = source.replaceAll("locale::EN_US", "locale::FR");
  }
  writeFileSync(`${base}/fr/${file}`, source);
}
const unused = [...dictionary.keys()].filter((key) => !READ.has(key));
if (process.argv.includes("--list")) {
  console.log([...new Set(missing)].join("\n"));
} else if (missing.length || unused.length) {
  if (missing.length) console.error(`Sans traduction :\n${[...new Set(missing)].join("\n")}`);
  if (unused.length) console.error(`Inutilisées :\n${unused.map((key) => key.replace("\0", "\t")).join("\n")}`);
  process.exit(1);
} else console.log(`${dictionary.size} textes traduits`);
