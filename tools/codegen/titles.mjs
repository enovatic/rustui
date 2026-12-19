// Ecrit crates/rustui-site/data/titles.en.txt : titres anglais d'origine (MIT), dans l'ordre de la liste francaise.
import { readdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";
const ROOT = resolve(import.meta.dirname, "../..");
const upstream = join(ROOT, ".tools/upstream/reui/registry-reui/bases/base/components");
const titles = new Map();
for (const dir of readdirSync(upstream)) {
  const meta = join(upstream, dir, "meta.json");
  if (existsSync(meta)) for (const e of JSON.parse(readFileSync(meta, "utf8"))) titles.set(e.name, (e.title ?? e.label).trim().replace(/\.$/, ""));
}
const data = join(ROOT, "crates/rustui-site/data");
let category = "";
const missing = [];
const out = readFileSync(join(data, "titles.fr.txt"), "utf8").split(/\r?\n/).filter(Boolean).map((line) => {
  if (line.startsWith("#")) { category = line.slice(1); return line; }
  const number = line.split(" ")[0], id = `c-${category}-${number}`;
  if (!titles.has(id)) missing.push(id);
  return `${number} ${titles.get(id)}`;
});
if (missing.length) { console.error(`sans titre anglais : ${missing.join(", ")}`); process.exit(1); }
writeFileSync(join(data, "titles.en.txt"), out.join("\n") + "\n");
console.log(`${titles.size} titres connus, ${out.length} lignes`);
