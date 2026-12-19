// Genere crates/rustui/src/tw_tables.rs depuis la configuration embarquee du paquet npm `cn`.
import { writeFileSync } from "node:fs";
import { defaultConfig } from "../../.tools/oracle/node_modules/cn/dist/config.js";

const cfg = defaultConfig();
const groups = Object.keys(cfg.classGroups);
const gid = new Map(groups.map((g, i) => [g, i]));
const nodes = [];
const mk = () => (nodes.push({ next: new Map(), v: [], g: 0xffff }), nodes.length - 1);
const part = (n, path) => {
  for (const p of path.split("-")) {
    if (!nodes[n].next.has(p)) nodes[n].next.set(p, mk());
    n = nodes[n].next.get(p);
  }
  return n;
};
const walk = (defs, n, g) => {
  for (const d of defs) {
    if (typeof d === "string") nodes[d === "" ? n : part(n, d)].g = g;
    // Le paquet cn serialise ses validateurs ($v) et ses renvois au theme ($t).
    else if (d.$t) walk(cfg.theme[d.$t] ?? [], n, g);
    else if (d.$v) nodes[n].v.push([d.$v.replace(/^is/, ""), g]);
    else for (const [k, v] of Object.entries(d)) walk(v, part(n, k), g);
  }
};
mk();
for (const g of groups) walk(cfg.classGroups[g], 0, gid.get(g));

const q = JSON.stringify;
const cmp = (a, b) => (a[0] < b[0] ? -1 : 1);
const ids = (l) => `&[${(l ?? []).map((g) => gid.get(g)).filter((x) => x !== undefined).join(", ")}]`;
const used = [...new Set(nodes.flatMap((n) => n.v.map((v) => v[0])))].sort();
let s = `// @generated par tools/codegen/tw-tables.mjs depuis le paquet npm cn (MIT, shadcn), compatible tailwind-merge (MIT, Dany Castillo). Ne pas modifier.\n\n`;
s += `#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum V {\n${used.map((u) => `    ${u},`).join("\n")}\n}\n\n`;
s += `pub struct Node {\n    pub next: &'static [(&'static str, u16)],\n    pub validators: &'static [(V, u16)],\n    pub group: u16,\n}\n\npub const NONE: u16 = u16::MAX;\n\n`;
s += `#[rustfmt::skip]\npub static NODES: &[Node] = &[\n${nodes.map((n) => `    Node { next: &[${[...n.next].sort(cmp).map(([k, v]) => `(${q(k)}, ${v})`).join(", ")}], validators: &[${n.v.map(([v, g]) => `(V::${v}, ${g})`).join(", ")}], group: ${n.g === 0xffff ? "NONE" : n.g} },`).join("\n")}\n];\n\n`;
s += `/// Groupes ecrases par chaque groupe, puis ceux ecrases seulement avec un suffixe \`/x\`.\n#[rustfmt::skip]\npub static CONFLICTS: &[(&[u16], &[u16])] = &[\n${groups.map((g) => `    (${ids(cfg.conflictingClassGroups[g])}, ${ids(cfg.conflictingClassGroupModifiers[g])}), // ${g}`).join("\n")}\n];\n\n`;
s += `pub static POSTFIX_LOOKUP: &[u16] = ${ids(cfg.postfixLookupClassGroups)};\n\n`;
s += `#[rustfmt::skip]\npub static ORDER_SENSITIVE: &[&str] = &[${cfg.orderSensitiveModifiers.map(q).join(", ")}];\n`;
writeFileSync(new URL("../../crates/rustui/src/tw_tables.rs", import.meta.url), s);
console.log(groups.length, "groupes", nodes.length, "noeuds", used.join(" "));
