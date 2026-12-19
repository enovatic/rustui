// Compare au pixel pres React (HTML + CSS d'origine) et Leptos (HTML + notre CSS) dans un vrai Chrome.
//   node visual.mjs [--styles nova,vega] [--widths 1280,390] [--themes light,dark] [--filter regex] [--tabs 6]
// Prerequis : Chrome lance par .tools/rea-browser.ps1, et donnees produites par run.sh.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join, resolve } from "node:path";

const OUT = resolve(import.meta.dirname, "../../target/parity");
const opt = (name, fallback) => { const i = process.argv.indexOf(`--${name}`); return i < 0 ? fallback : process.argv[i + 1]; };
const styles = opt("styles", "vega,nova,maia,lyra,mira,luma,sera,rhea").split(",");
const widths = opt("widths", "1280,390").split(",").map(Number);
const themes = opt("themes", "light,dark").split(",");
const filter = new RegExp(opt("filter", "."));
const load = (f) => JSON.parse(readFileSync(join(OUT, f), "utf8"));
const html = { react: load("react.json"), rust: load("leptos.json") };
const css = { react: readFileSync(join(OUT, "css/react.css")), rust: readFileSync(join(OUT, "css/rust.css")) };
const ids = Object.keys(html.rust).filter((id) => filter.test(id));
const groups = Object.groupBy(ids, (id) => id.replace(/^c-|-\d+$/g, ""));

// Figer ce qui bouge, et donner aux deux cotes la meme police de repli.
const ATTEMPTS = 12;
const FREEZE = `*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}
:root{--font-inter:Arial,sans-serif}`;
const page = (side, style, theme, list) => `<!doctype html><html class="${theme === "dark" ? "dark" : ""}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<link rel="stylesheet" href="/${side}.css"><style>${FREEZE}</style></head><body class="style-${style}">
${list.map((id) => `<section id="x-${id}" style="padding:16px;width:100%">${html[side][id]}</section>`).join("\n")}</body></html>`;
const server = createServer((req, res) => {
  const url = new URL(req.url, "http://x");
  const sheet = url.pathname.match(/^\/(react|rust)\.css$/);
  if (sheet) return res.writeHead(200, { "content-type": "text/css" }).end(css[sheet[1]]);
  const [, side, style, theme, group] = url.pathname.split("/");
  if (!html[side] || !groups[group]) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": "text/html" }).end(page(side, style, theme, groups[group]));
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const origin = `http://127.0.0.1:${server.address().port}`;

const PORT = process.env.CDP_PORT ?? 9222;

/** Un onglet, et de quoi y ouvrir et photographier un groupe d'exemples. */
async function tab() {
  const target = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, ko) => { ws.onopen = ok; ws.onerror = ko; });
  const pending = new Map(); const listeners = new Map(); let seq = 0;
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.ko(new Error(m.error.message)) : p.ok(m.result); }
    else { listeners.get(m.method)?.(m.params); listeners.delete(m.method); }
  };
  const cdp = (method, params = {}) => new Promise((ok, ko) => { pending.set(++seq, { ok, ko }); ws.send(JSON.stringify({ id: seq, method, params })); });
  const once = (method) => new Promise((ok) => listeners.set(method, ok));
  await cdp("Page.enable");
  await cdp("Network.enable");
  // Hors ligne sauf notre serveur : memes images manquantes des deux cotes, resultat reproductible.
  await cdp("Network.setBlockedURLs", { urls: ["https://*"] });

  async function open(side, style, theme, group) {
    const loaded = once("Page.loadEventFired");
    await cdp("Page.navigate", { url: `${origin}/${side}/${style}/${theme}/${group}` });
    await loaded;
    const expression = `document.fonts.ready.then(()=>JSON.stringify([...document.querySelectorAll("section")].map(s=>{const r=s.getBoundingClientRect();return[s.id.slice(2),r.x,r.y+scrollY,r.width,r.height]})))`;
    const { result } = await cdp("Runtime.evaluate", { expression, awaitPromise: true });
    return JSON.parse(result.value);
  }
  // Chrome refuse parfois une capture quand plusieurs onglets sont photographies a la fois : elle est redemandee.
  const shot = async ([, x, y, width, height], tries = 5) => {
    try {
      return (await cdp("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x, y, width, height: Math.max(height, 1), scale: 1 } })).data;
    } catch (error) {
      if (!tries) throw error;
      await new Promise((ok) => setTimeout(ok, 500));
      return shot([, x, y, width, height], tries - 1);
    }
  };
  return { cdp, open, shot, close: async () => { await fetch(`http://127.0.0.1:${PORT}/json/close/${target.id}`); ws.close(); } };
}
const whole = (boxes) => ["", 0, 0, boxes[0][3], boxes.at(-1)[2] + boxes.at(-1)[4]];
// Chrome refuse une capture plus haute que sa plus grande texture : une page tres haute est prise exemple par exemple.
const TALL = 12000;
const capture = async (chrome, boxes) => {
  const all = whole(boxes);
  if (all[4] <= TALL) return chrome.shot(all);
  const parts = [];
  for (const box of boxes) parts.push(await chrome.shot(box));
  return parts.join("|");
};

// La rasterisation de Chrome varie parfois d'une capture a l'autre pour une meme page. Un ecart n'est leve que si
// les deux cotes finissent par produire exactement la meme image ; aucune tolerance de couleur ou de position.
// Un ecart deja explique sur le site est releve apres quelques essais seulement.
const explained = new Set(JSON.parse(readFileSync(resolve(OUT, "../../tools/parity/divergences.json"), "utf8")).flatMap((d) => d.examples));
async function recheck({ open, shot }, style, theme, group) {
  const open_ = new Map(), kept = [];
  for (let i = 0; i < ATTEMPTS && (i === 0 || open_.size); i++) {
    for (const side of ["react", "rust"]) for (const s of await open(side, style, theme, group)) {
      const id = s[0];
      if (i === 0 && !open_.has(id)) open_.set(id, { id, seen: { react: new Set(), rust: new Set() }, boxes: {} });
      const entry = open_.get(id);
      if (!entry) continue;
      entry.boxes[side] = s.slice(3);
      entry.seen[side].add(await shot(s));
    }
    for (const [id, e] of open_) if ([...e.seen.react].some((x) => e.seen.rust.has(x))) { if (i) unstable++; open_.delete(id); }
    else if (i >= 3 && explained.has(id)) { kept.push(e); open_.delete(id); }
  }
  return [...kept, ...open_.values()];
}

rmSync(join(OUT, "visual"), { recursive: true, force: true });
mkdirSync(join(OUT, "visual"), { recursive: true });
let unstable = 0, compared = 0, blank = 0; const failures = [];
const jobs = widths.flatMap((width) => styles.flatMap((style) => themes.flatMap((theme) => Object.keys(groups).map((group) => ({ width, style, theme, group })))));
await Promise.all(Array.from({ length: Number(opt("tabs", 6)) }, async () => {
  let chrome = await tab(), wide = 0;
  for (let job = jobs.shift(); job; job = jobs.shift()) {
    const { width, style, theme, group, tries = 0 } = job;
    try {
    if (width !== wide) await chrome.cdp("Emulation.setDeviceMetricsOverride", { width: (wide = width), height: 900, deviceScaleFactor: 1, mobile: false });
    const a = await chrome.open("react", style, theme, group), pa = await capture(chrome, a);
    const b = await chrome.open("rust", style, theme, group), pb = await capture(chrome, b);
    const found = pa === pb ? [] : await recheck(chrome, style, theme, group);
    compared += groups[group].length;
    blank += a.filter((s) => s[4] <= 32).length;
    for (const f of found) {
      const name = `${f.id}.${style}.${theme}.${width}`;
      failures.push({ name, react: f.boxes.react, rust: f.boxes.rust });
      for (const side of ["react", "rust"]) writeFileSync(join(OUT, "visual", `${name}.${side}.png`), Buffer.from([...f.seen[side]][0], "base64"));
    }
    } catch (error) {
      // Un onglet use apres des centaines de captures finit par les refuser : le groupe est refait dans un onglet neuf.
      console.error(`${style} ${theme} ${width} ${group} : ${error.message}`);
      if (tries >= 3) throw error;
      jobs.unshift({ ...job, tries: tries + 1 });
      await chrome.close();
      chrome = await tab(); wide = 0;
    }
  }
  await chrome.close();
}));
failures.sort((a, b) => a.name.localeCompare(b.name));
server.closeAllConnections(); server.close();
writeFileSync(join(OUT, "visual.json"), JSON.stringify(failures, null, 1));
console.log(`${compared - failures.length}/${compared} rendus identiques au pixel (${ids.length} exemples, ${styles.length} styles, ${themes.length} themes, largeurs ${widths.join(" et ")}) ; ${blank} rendus vides ; ${unstable} captures instables levees`);
for (const f of failures.slice(0, 25)) console.log(" ", f.name, "react", f.react.join("x"), "rust", f.rust.join("x"));
process.exitCode = failures.length ? 1 : 0;
