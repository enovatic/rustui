// Banc des graphiques : dessin au repos, survol, clavier et fenetre etroite, DOM compare des deux cotes.
//   node charts.mjs [filtre-regex] [--details N]
// Prerequis : Chrome lance par .tools/rea-browser.ps1 ; behavior.sh compile les deux cotes.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, page_tools, press, serve, tab } from "./chrome.mjs";

const args = process.argv.slice(2), at = args.indexOf("--details");
const details = at >= 0 ? Number(args.splice(at, 2)[1]) : 0, filter = new RegExp(args[0] ?? ".");
const FIRST_ROUND = 19, COUNT = 25; // A partir du 19, camemberts et radars : carres, ils se visent ailleurs.
const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));

/** Lignes comparables d'un dessin : identifiants engendres et artefacts de React (`undefined`) ecartes.
 *  Leptos enveloppe d'un `<g>` nu chaque fragment SVG fixe place dans `<defs>` : il ne dessine rien. */
const lines = (html) => {
  const out = [], bare = []; let d = 0, defs = false;
  for (const m of html.replace(/<!--.*?-->/g, "").replaceAll("&gt;",">").replace(/chart-(_r_\w+_|(?:rust|re)ui-\d+)/g,"chart-ID").matchAll(/<(\/?)([\w:-]+)((?:\s+[^\s=>]+(?:="[^"]*")?)*)\s*(\/?)>|([^<]+)/g)) {
    if (m[5]) { if (out.at(-1)?.startsWith("T ")) out[out.length - 1] += m[5]; else { if (m[5].trim()) out.push("T " + m[5].trim()); }; continue; }
    if (m[1]) { if (m[2] === "g" && bare.at(-1) === d) { bare.pop(); continue; } d--; if (m[2] === "defs") defs = false; continue; }
    if (m[2] === "defs") defs = true;
    if (m[2] === "g" && defs && !m[3].trim()) { bare.push(d); continue; }
    const at = [...m[3].matchAll(/([^\s=]+)(?:="([^"]*)")?/g)].map(([, k, v = ""]) => [k.replace("xlink:", ""), v])
      .filter(([k, v]) => !(k === "name" && v === "undefined") && k !== "data-recharts-item-id" && k !== "xmlns")
      .map(([k, v]) => {
        v = v.replace(/\d+\.\d{10,}/g, (n) => String(+Number(n).toFixed(9))).replace(/\bundefined\b/g, "").replace(/(_r_\w+_|-?[rR]eui-\d+|recharts\d+-clip|animationClipPath-[\w-]+|recharts-(bar|area|line|pie|radar|radial-line|radial-bar|radialbar)-[\w-]*\d[\w-]*)/g, "ID");
        if (k === "id" || k === "data-chart") v = v.replace(/chart-[\w-]+$/, (x) => (/^chart\d/.test(x) ? x : "ID"));
        if (k === "class") v = v.split(/\s+/).filter(Boolean).sort().join(" ");
        if (k === "style") v = v.replaceAll("&quot;", "").split(";").map((x) => x.trim().replace(/:\s+/g, ":").replace(/,\s+/g, ",")).map((x) => x.replace(/:0$/, ":0px").replace(/ ease$/, "").replace("translateY(0px)", "none").replace(/\d+\.\d{3,}/g, (n) => String(+Number(n).toPrecision(6)))).filter(Boolean).sort().join(";");
        return `${k}=${v}`;
      }).sort();
    out.push(" ".repeat(d) + "<" + m[2] + " " + at.join(" | "));
    if (!m[4] && !/^(br|img|input|hr)$/.test(m[2])) d++;
  }
  return out;
};

/** Ecarts ligne a ligne, en se recalant dans une petite fenetre. */
const compare = (x, y) => {
  const diff = [];
  for (let i = 0, j = 0; i < x.length || j < y.length; ) {
    if (x[i] === y[j]) { i++; j++; continue; }
    let found = null;
    for (let s = 1; s < 14 && !found; s++) for (let p = 0; p <= s; p++) if (x[i + p] !== undefined && x[i + p] === y[j + s - p]) { found = [p, s - p]; break; }
    const [p, r] = found ?? [1, 1];
    diff.push(...x.slice(i, i + p).map((l) => `- ${l}`), ...y.slice(j, j + r).map((l) => `+ ${l}`));
    i += p; j += r;
  }
  return diff;
};

async function play({ cdp, run, load, errors }, side, n) {
  const steps = [], move = (x, y) => cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  const size = (width) => cdp("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
  const record = async (name, ms) => { await wait(ms); steps.push([name, await run("document.body.querySelector(':scope > div').innerHTML")]); };
  errors.length = 0;
  await move(900, 800);
  await load(`${server.origin}/${side}#c-chart-${n}`);
  await record("repos", 2600);
  const points = n >= FIRST_ROUND ? [[220, 150], [100, 260], [165, 220]] : [[130, 230], [241, 200], [385, 265]];
  for (const [i, point] of points.entries()) { await move(...point); await record(`survol ${i + 1}`, 1250); }
  await move(900, 800); await record("sortie", 1250);
  await press(cdp, "Tab"); await record("focus", 600);
  await press(cdp, "ArrowRight"); await record("droite", 600);
  for (const key of ["ArrowRight", "ArrowRight", "ArrowLeft"]) await press(cdp, key);
  await record("gauche", 600);
  await press(cdp, "Escape"); await record("echap", 600);
  await size(390); await record("390 px", 2300); await size(1280);
  return { steps, errors: [...errors] };
}

const server = await serve();
const chrome = await tab((tools) => new Function(`return (${tools})()`)(), String(page_tools));
const bad = {}; let tested = 0, same = 0, total = 0, thrown = 0;
for (let n = 1; n <= COUNT; n++) {
  const id = `c-chart-${n}`;
  if (!filter.test(id)) continue;
  const react = await play(chrome, "react", n), rust = await play(chrome, "rust", n);
  tested++; if (rust.errors.length) { thrown++; console.log(id, rust.errors[0]); }
  react.steps.forEach(([step, html], i) => {
    const diff = compare(lines(html), lines(rust.steps[i][1])); total++;
    if (diff.length) (bad[`graphique ${id}`] ??= []).push([step, diff]); else same++;
  });
}
await chrome.close(); server.close();
writeFileSync(join(OUT, "gesture-graphiques.json"), JSON.stringify({ tested, same, total, bad, thrown }, null, 1));
console.log(`${tested - Object.keys(bad).length}/${tested} scenes identiques (${same}/${total} etapes) ; ${thrown} avec erreurs console`);
for (const [name, steps] of Object.entries(bad)) for (const [step, diff] of steps) if (details) console.log(`== ${name} : ${step}\n${diff.slice(0, details).map((l) => l.slice(0, 400)).join("\n")}`);
