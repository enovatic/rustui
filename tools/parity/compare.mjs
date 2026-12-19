// Compare le DOM des exemples Leptos a celui des exemples React d'origine.
//   node compare.mjs [filtre-regex] [--details N]
// Meme arbre + memes attributs + memes classes + meme feuille de style = meme rendu.
import { readFileSync, writeFileSync } from "node:fs";
import { parseFragment, serialize } from "parse5";

const args = process.argv.slice(2);
const at = args.indexOf("--details");
const details = at >= 0 ? Number(args[at + 1]) : 6;
const filter = new RegExp(args[0] && !args[0].startsWith("--") ? args[0] : ".");
const load = (f) => JSON.parse(readFileSync(new URL(`../../target/parity/${f}`, import.meta.url), "utf8"));
const react = load("react.json"), rust = load("leptos.json");

// Le decoupage des textes en noeuds compte aussi : le navigateur ne dessine pas "ab" comme "a" suivi de "b".
// Seuls ecarts ignores : identifiants aleatoires de Base UI, et ordre des classes ou des declarations CSS
// (sans effet, la feuille de style etant commune).
const ID_ATTR = /^(id|for|data-id|data-chart|aria-(controls|labelledby|describedby|owns|activedescendant))$/;
const RANDOM_ID = /^rustui-|^reui-|base-ui-|_R_|«|:r|^Dnd/;
const normAttrs = (n) => Object.fromEntries(n.attrs
  .filter((a) => !(a.name === "class" && !a.value.trim())) // class="" equivaut a l'absence de classe
  .map((a) => [a.name, ID_ATTR.test(a.name) && RANDOM_ID.test(a.value) ? "*" : a.name === "class" ? a.value.split(/\s+/).filter(Boolean).sort().join(" ") : a.name === "style" ? a.value.split(";").map((s) => s.trim().replace(/\s*:\s*/, ":")).filter(Boolean).sort().join(";") : a.value])
  .sort(([a], [b]) => (a < b ? -1 : 1)));

function tree(nodes) {
  const out = [];
  for (const n of nodes) {
    if (n.nodeName === "#comment") continue;
    // React 19 injecte des <link rel="preload"> pour les images : simple indice reseau, sans rendu.
    if (n.nodeName === "link" && n.attrs.some((a) => a.name === "rel" && a.value === "preload")) continue;
    // Regle que React remonte dans <head> : la notre est dans la feuille de style.
    if (n.nodeName === "style" && n.attrs.some((a) => a.name === "data-href")) continue;
    // Couleurs d'un graphique, rangees sous son identifiant : posees au montage comme lui, charts.mjs les verifie.
    if (n.nodeName === "style" && n.childNodes[0]?.value.includes("[data-chart=")) continue;
    if (n.nodeName === "#text") {
      out.push(n.value);
    } else out.push({ tag: n.tagName, attrs: normAttrs(n), kids: tree((n.content ?? n).childNodes ?? []) });
  }
  return out.filter((x) => x !== "");
}

function diff(a, b, path, out) {
  if (typeof a === "string" || typeof b === "string" || !a || !b) {
    if (a !== b) out.push(`${path}: attendu ${show(a)} / obtenu ${show(b)}`);
    return;
  }
  if (a.tag !== b.tag) return void out.push(`${path}: <${a.tag}> / <${b.tag}>`);
  const here = `${path}/${a.tag}${a.attrs["data-slot"] ? `[${a.attrs["data-slot"]}]` : ""}`;
  for (const k of new Set([...Object.keys(a.attrs), ...Object.keys(b.attrs)]))
    // Identifiant tire au sort : notre version le donne apres le montage, le banc de comportement verifie alors les liens.
    if (a.attrs[k] === "*" || b.attrs[k] === "*") continue;
    else if (a.attrs[k] !== b.attrs[k]) {
      if (k === "class") {
        const x = new Set((a.attrs[k] ?? "").split(" ")), y = new Set((b.attrs[k] ?? "").split(" "));
        out.push(`${here} class: manque {${[...x].filter((c) => !y.has(c)).join(" ")}} en trop {${[...y].filter((c) => !x.has(c)).join(" ")}}`);
      } else out.push(`${here} @${k}: attendu ${show(a.attrs[k])} / obtenu ${show(b.attrs[k])}`);
    }
  for (let i = 0; i < Math.max(a.kids.length, b.kids.length); i++) diff(a.kids[i], b.kids[i], here, out);
}
const show = (x) => (x === undefined ? "rien" : typeof x === "string" ? JSON.stringify(x.slice(0, 70)) : `<${x.tag}>`);

// Un navigateur coupe le HTML invalide, un bouton dans un bouton par exemple : la page ne peut plus etre hydratee.
const tags = (html) => [...html.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<([a-z][a-z0-9-]*|\/(?:a|button|div|li|p|span))\b/gi)].map((m) => m[1].toLowerCase()).join(" ");
const split = (html) => tags(html) !== tags(serialize(parseFragment(html)));

const bad = {}; let same = 0;
for (const id of Object.keys(rust).filter((k) => filter.test(k))) {
  const out = [];
  diff({ tag: "root", attrs: {}, kids: tree(parseFragment(react[id]).childNodes) }, { tag: "root", attrs: {}, kids: tree(parseFragment(rust[id]).childNodes) }, "", out);
  if (split(rust[id])) out.unshift("/html invalide: balises deplacees par le navigateur");
  if (out.length) bad[id] = out; else same++;
}
writeFileSync(new URL("../../target/parity/diff.json", import.meta.url), JSON.stringify(bad, null, 1));
writeFileSync(new URL("../../target/parity/identical.json", import.meta.url), JSON.stringify(Object.keys(rust).filter((k) => !bad[k])));
console.log(`${same}/${same + Object.keys(bad).length} exemples au DOM identique (reference : ${Object.keys(react).length})`);
const kinds = {};
for (const [id, l] of Object.entries(bad)) { const k = l[0].replace(/^(\/[^ ]+)*?(\/[^/ ]+)(?=[ :])/, "$2").slice(0, 190); (kinds[k] ??= []).push(id); }
for (const [k, ids] of Object.entries(kinds).sort((a, b) => b[1].length - a[1].length).slice(0, details)) console.log(`  ${ids.length}x ${k}  (${ids.slice(0, 3).join(" ")})`);
process.exitCode = Object.keys(bad).length ? 1 : 0;
