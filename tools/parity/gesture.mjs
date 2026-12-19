// Joue des gestes complets (glisser, doigt, molette, frappe, collage, attente) sur les exemples React et Leptos,
// puis compare DOM, focus et pixels a chaque etape.
//   node gesture.mjs [filtre-regex sur "scene id"] [--details N] [--no-pixels]
// Prerequis : Chrome lance par .tools/rea-browser.ps1 ; behavior.sh compile les deux cotes.
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, page_tools, press, serve, tab } from "./chrome.mjs";
import { stopClock } from "./clock.mjs";
import { difference } from "./png.mjs";
import { SCENES } from "./scenes.mjs";

const args = process.argv.slice(2);
const at = args.indexOf("--details"), details = at >= 0 ? Number(args[at + 1]) : 10;
const filter = new RegExp(args[0] && !args[0].startsWith("--") ? args[0] : "."), pixels = !args.includes("--no-pixels");
const html = JSON.parse(readFileSync(join(OUT, "leptos.json"), "utf8"));

function bench(tools, clocks) {
  // Le calendrier d'evenements part de maintenant : l'horloge est arretee pour que l'original, joue avant, montre la meme heure.
  if (/^#c-event-calendar-/.test(location.hash)) {
    (0, eval)(clocks["2025-09-10T10:24:00"]);
  }
  const { settle, snapshot } = new Function(`return (${tools})()`)();
  const all = (selector) => [...document.querySelectorAll(selector)].filter((el) => el.checkVisibility() && (el.getBoundingClientRect().width || el.getBoundingClientRect().height));
  let paused = [], stale = [];
  return {
    settle, snapshot,
    count: (selector) => all(selector).length,
    box: (selector, i) => { const r = all(selector)[i]?.getBoundingClientRect(); return r && [r.x, r.y, r.width, r.height]; },
    reveal: (selector, i) => all(selector)[i]?.scrollIntoView({ block: "center" }),
    focus: (selector, i) => all(selector)[i]?.focus(),
    read: (selector, i, name) => all(selector)[i]?.getAttribute(name),
    /** Largeur de la fenetre, remise a 1280 au prochain chargement. */
    size: (width) => { sized = width !== 1280; return cdp("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false }); },
    paste: (text) => {
      const clipboardData = new DataTransfer();
      clipboardData.setData("text/plain", text);
      if (document.activeElement.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true }))) document.execCommand("insertText", false, text);
    },
    /** Joue Ctrl+C ou Ctrl+X et rend ce que la page a mis dans le presse-papiers. */
    copy: (type) => {
      const clipboardData = new DataTransfer();
      document.activeElement.dispatchEvent(new ClipboardEvent(type, { clipboardData, bubbles: true, cancelable: true }));
      return JSON.stringify([clipboardData.getData("text/plain"), clipboardData.getData("text/html")]);
    },
    /** Retient les ecritures de la page au lieu de toucher au presse-papiers de la machine. */
    clipboard: () => { window.written = null; navigator.clipboard.writeText = async (text) => { window.written = text; }; },
    written: () => JSON.stringify(window.written ?? null),
    /** Remplace la pipette du navigateur, qui attend un clic hors de la page. */
    dropper: (sRGBHex) => { window.EyeDropper = class { open() { return sRGBHex ? Promise.resolve({ sRGBHex }) : Promise.reject(new DOMException("annule", "AbortError")); } }; },
    /** Arrete l'horloge de la page : "maintenant" donne la meme heure des deux cotes. */
    clock: (text) => { (0, eval)(clocks[text]); },
    /** Espace les points d'un trait de 16 ms, quelle que soit la machine : l'epaisseur de l'encre depend de la vitesse. */
    stamps: () => { let t = 1000; const seen = new WeakMap(); Object.defineProperty(Event.prototype, "timeStamp", { configurable: true, get() { if (this.eventPhase) return t; if (!seen.has(this)) seen.set(this, (t += 16)); return seen.get(this); } }); },
    /** Date les mouvements d'apres la distance parcourue : un geste a le meme elan quel que soit le nombre d'evenements regroupes. */
    pace: (speed) => {
      let t = 1000, from = null; const seen = new WeakMap(), real = Object.getOwnPropertyDescriptor(Event.prototype, "timeStamp").get;
      const mark = (ev) => { const p = ev.touches ? ev.touches[0] : ev; t += p && from ? (Math.abs(p.clientX - from[0]) + Math.abs(p.clientY - from[1])) / speed : 1; if (p) from = [p.clientX, p.clientY]; seen.set(ev, t); };
      for (const name of ["mousedown", "mousemove", "mouseup", "touchstart", "touchmove", "touchend"]) window.addEventListener(name, mark, { capture: true, passive: true });
      Object.defineProperty(Event.prototype, "timeStamp", { configurable: true, get() { return seen.get(this) ?? real.call(this); } });
    },
    /** Modifie la page de l'exterieur, pareil des deux cotes. */
    poke: (code) => { (0, eval)(code); },
    /** Joue un stylet ou un doigt, avec sa pression. */
    pointer: (type, selector, i, fx, fy, options) => {
      const el = all(selector)[i], r = el.getBoundingClientRect();
      const ev = new PointerEvent(type, { bubbles: true, cancelable: true, isPrimary: true, pointerId: 77, clientX: r.x + r.width * fx, clientY: r.y + r.height * fy, ...options });
      Object.defineProperty(ev, "timeStamp", { value: (window.pointerTime = (window.pointerTime ?? 0) + 16) });
      el.dispatchEvent(ev);
      return ev.defaultPrevented;
    },
    /** Retient les telechargements au lieu de les lancer. */
    downloads: () => { window.saved = []; HTMLAnchorElement.prototype.click = function () { window.saved.push([this.download, this.href]); }; },
    downloaded: () => JSON.stringify(window.saved),
    /** Fige le hasard : les deux cotes attendent le meme temps. */
    random: (value) => { Math.random = () => value; },
    // Un menu ouvert dont l'original laisse `aria-expanded=false` : voir `expanded`, plus bas.
    freeze: () => { stale = [...document.querySelectorAll("[data-popup-open][aria-expanded=false]")]; for (const el of stale) { el.setAttribute("aria-expanded", "true"); for (const a of el.getAnimations()) a.finish(); } for (const a of document.getAnimations()) if (!Number.isFinite(a.effect?.getComputedTiming().endTime)) { a.pause(); a.currentTime = 0; paused.push(a); } },
    thaw: () => { for (const el of stale) el.setAttribute("aria-expanded", "false"); for (const a of paused) a.play(); paused = []; },
  };
}

// Base UI 1.5.0 laisse `aria-expanded=false` sur le bouton d'un menu ouvert ; le portage annonce l'etat reel.
// dnd-kit laisse sur les elements tries la transition de son dernier rendu, sans deplacement a animer : elle est sans effet.
// Les regles de filtre ajoutees portent un identifiant genere, different des deux cotes.
const expanded = (lines) => lines.filter((l) => !/\[(?:sortable-item|kanban-item|kanban-column)\](?::\d+)? style=transition: transform (?:200ms|linear)$/.test(l)).map((l) => l.replace(/data-value=\d{13}-0\.\d+$/, "data-value=#").replace(/(?:_r_\w+_|rustui)-?(f\d+)\b/g, "$1")).map((l) => {
  const at = l.match(/^(.*\[(?:(?:dropdown-menu|menubar|color-picker-format)-trigger|event-calendar-view-switcher)\](?::\d+)?) aria-expanded=false$/)?.[1];
  return at && lines.includes(`${at} data-popup-open=`) ? `${at} aria-expanded=true` : l;
});

const CLOCKS = Object.fromEntries(["2025-09-10T10:24:00", "2026-03-05T16:38:47"].map((time) => [time, stopClock(time)]));
const server = await serve();
const chrome = await tab(bench, String(page_tools), CLOCKS);
const { cdp, run, load, errors } = chrome;
const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));

// Gestes ajoutes apres coup, hors de `play` pour garder les enregistrements de l'original deja faits.
const extras = (call) => ({ copy: (type = "copy") => call("copy", type), clipboard: () => call("clipboard"), written: () => call("written"), dropper: (hex) => call("dropper", hex), clock: (text) => call("clock", text), random: (value) => call("random", value), stamps: () => call("stamps"), pointer: (...a) => call("pointer", ...a), downloads: () => call("downloads"), downloaded: () => call("downloaded"), pace: (speed) => call("pace", speed), poke: (code) => call("poke", code) });
const EXTRAS = "...extras(call), ";

let sized = false;
async function play(side, scene, id) {
  errors.length = 0;
  const steps = [];
  let held = false, where = [0, 0], touching = false;
  const call = (name, ...a) => run(`bench.${name}(${a.map((x) => JSON.stringify(x)).join(", ")})`);
  const mouse = (type, extra = {}) => cdp("Input.dispatchMouseEvent", { type, x: where[0], y: where[1], button: held || type !== "mouseMoved" ? "left" : "none", buttons: held ? 1 : 0, clickCount: type === "mouseMoved" ? 0 : 1, ...extra });
  const g = {
    id, ...extras(call), wait,
    count: (selector) => call("count", selector),
    read: (selector, i, name) => call("read", selector, i, name),
    /** Point d'un element, en fraction de sa boite. */
    at: async (selector, i = 0, fx = 0.5, fy = 0.5) => { const r = await call("box", selector, i); if (!r) throw new Error(`absent : ${selector} ${i}`); return [r[0] + r[2] * fx, r[1] + r[3] * fy]; },
    reveal: (selector, i = 0) => call("reveal", selector, i),
    focus: (selector, i = 0) => call("focus", selector, i),
    open: async () => { if (held) await g.up(); await load(`${server.origin}/${side}${scene.toasts ? "?toasts" : ""}#${id}`); await g.move([1270, 890]); await call("settle"); },
    move: async (p) => { where = p.map((x) => Math.round(x * 2) / 2); if (touching) return cdp("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: where[0], y: where[1] }] }); await mouse("mouseMoved"); },
    down: async (p, extra) => { if (p) await g.move(p); held = true; await mouse("mousePressed", extra); },
    up: async (extra) => { held = false; await mouse("mouseReleased", extra); },
    // Entre les deux, une image au moins : le focus donne a l'appui precede toujours le relachement.
    click: async (p) => { await g.down(p); await wait(50); await g.up(); },
    double: async (p) => { await g.click(p); await g.down(null, { clickCount: 2 }); await g.up({ clickCount: 2 }); },
    touch: async (p) => { where = p; touching = true; await cdp("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: p[0], y: p[1] }] }); },
    lift: async () => { touching = false; await cdp("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] }); },
    /** Deplace le pointeur par etapes regulieres. */
    slide: async ([dx, dy], n = 6, pause = 16) => { const [x, y] = where; for (let i = 1; i <= n; i++) { await g.move([x + (dx * i) / n, y + (dy * i) / n]); await wait(pause); } },
    wheel: async (p, dx, dy) => { await g.move(p); await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x: where[0], y: where[1], deltaX: dx, deltaY: dy }); },
    key: async (...keys) => { for (const k of keys) await press(cdp, k); },
    paste: (text) => call("paste", text),
    record: async (name, { shot = true } = {}) => {
      await call("settle");
      const step = { name, lines: await call("snapshot") };
      if (shot && pixels) { await call("freeze"); step.png = (await cdp("Page.captureScreenshot", { format: "png" })).data; await call("thaw"); }
      steps.push(step);
    },
    /** Retient une mesure comparee telle quelle. */
    note: (name, value) => steps.push({ name, lines: [String(value)] }),
  };
  if (sized) await g.size(1280);
  await g.open();
  try { await scene.play(g); } catch (e) { steps.push({ name: `arret : ${e.message}`, lines: [] }); }
  return { steps, errors: [...new Set(errors)].map((e) => e.slice(0, 300)) };
}

// Le lissage des bords change de quelques niveaux d'une capture a l'autre de la meme page, original compris :
// on tolere 150 pixels a 24 niveaux sur 255, sur plus d'un million. Un trait d'un pixel de large est le curseur de saisie, qui clignote.
const alike = (a, b) => { if (a === b) return true; if (!a || !b) return false; const d = difference(Buffer.from(a, "base64"), Buffer.from(b, "base64")); return (d.count <= 150 && d.max <= 24) || (d.width === 1 && d.count <= 30); };
const cache = join(OUT, "gesture-react");
mkdirSync(cache, { recursive: true });
rmSync(join(OUT, "gesture"), { recursive: true, force: true }); mkdirSync(join(OUT, "gesture"), { recursive: true });
const bad = {}, thrown = {}; let same = 0, total = 0, shots = 0, sameShots = 0, count = 0;
for (const scene of SCENES) for (const id of [...Object.keys(html).filter((id) => scene.on(id, html[id])), ...(scene.fixtures ?? [])].filter((id) => filter.test(`${scene.name} ${id}`))) {
  const name = `${scene.name} ${id}`, file = join(cache, `${name.replace(/\W+/g, "-")}.json`), version = String(scene.play) + String(play).replace(EXTRAS, "");
  count++;
  let react = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : null;
  if (react?.version !== version || (pixels && !react.pixels)) writeFileSync(file, JSON.stringify((react = { version, pixels, ...(await play("react", scene, id)) })));
  const others = []; // Autres passages de l'original, joues seulement si une image differe.
  const compare = (rust) => {
    const out = [];
    if (react.steps.length !== rust.steps.length) out.push(["nombre d'etapes", `${react.steps.length} / ${rust.steps.length} (${rust.steps.at(-1)?.name})`]);
    react.steps.forEach(({ name: step, lines: raw, png }, i) => {
      const a = expanded(raw), b = expanded(rust.steps[i]?.lines ?? []), missing = a.filter((l) => !b.includes(l)), extra = b.filter((l) => !a.includes(l));
      const ok = a.join("\n") === b.join("\n"), drawn = !pixels || !png || [png, ...others.map((other) => other.steps[i]?.png)].some((seen) => alike(seen, rust.steps[i]?.png));
      if (!ok) out.push([step, ...(missing.length || extra.length ? [] : ["ordre different"]), ...missing.slice(0, 8).map((l) => `- ${l}`), ...extra.slice(0, 8).map((l) => `+ ${l}`)]);
      else if (!drawn) { out.push([step, "pixels"]); for (const [side, x] of [["react", png], ["rust", rust.steps[i].png]]) writeFileSync(join(OUT, "gesture", `${name.replace(/\W+/g, "-")}-${i}-${side}.png`), Buffer.from(x, "base64")); }
    });
    return out;
  };
  let rust = await play("rust", scene, id), out = compare(rust);
  // Un geste depend de l'instant ou la machine le joue : un ecart est rejoue une fois avant d'etre retenu.
  if (out.length) { const again = await play("rust", scene, id), other = compare(again); if (other.length < out.length) [rust, out] = [again, other]; }
  // Chrome ne lisse pas toujours le texte pareil apres un geste : l'image doit etre l'une de celles que l'original produit.
  for (let i = 0; i < 3 && out.some((o) => o[1] === "pixels"); i++) {
    others.push(await play("react", scene, id));
    out = compare(rust);
    if (out.length) { const again = await play("rust", scene, id), other = compare(again); if (other.length < out.length) [rust, out] = [again, other]; }
  }
  const unexpected = rust.errors.filter((e) => !react.errors.includes(e));
  if (unexpected.length) thrown[name] = unexpected;
  total += react.steps.length; same += Math.max(react.steps.length - out.length, 0);
  shots += react.steps.filter((s) => s.png).length; sameShots += react.steps.filter((s) => s.png).length - out.filter((o) => o[1] === "pixels").length;
  if (out.length) bad[name] = out;
}
await chrome.close(); server.close();
writeFileSync(join(OUT, "gesture.json"), JSON.stringify({ tested: count, same, total, shots, sameShots, bad, thrown }, null, 1));
console.log(`${count - Object.keys(bad).length}/${count} scenes identiques (${same}/${total} etapes) ; ${Object.keys(thrown).length} avec erreurs console`);
for (const [id, steps] of Object.entries(bad).slice(0, details)) console.log(`\n${id}\n  ${steps[0].map((l) => l.slice(0, 420)).join("\n  ")}${steps.length > 1 ? `\n  … ${steps.length - 1} autre(s) : ${steps.slice(1, 9).map((s) => s[0] + (s[1] === "pixels" ? " (pixels)" : "")).join(", ")}` : ""}`);
for (const [id, e] of Object.entries(thrown).slice(0, 5)) console.log("erreur", id, e[0]);
process.exitCode = Object.keys(bad).length ? 1 : 0;
