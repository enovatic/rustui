// Pilotage du Chrome lance par .tools/rea-browser.ps1 et service des deux cotes (React, Leptos) pour les bancs.
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, resolve } from "node:path";
import { CLOCK } from "./clock.mjs";

export const OUT = resolve(import.meta.dirname, process.env.PARITY_OUT ?? "../../target/parity");
/** Les donnees d'emojis du paquet MIT, servies sur place : les bancs n'ont pas acces au reseau. */
const EMOJIS = resolve(import.meta.dirname, "../../.tools/oracle/node_modules/emojibase-data");
const EMOJI_PAGE = `if (/c-emoji-/.test(location.hash)) {
  localStorage.clear();
  const own = window.fetch.bind(window), remote = /^https:\\/\\/cdn\\.jsdelivr\\.net\\/npm\\/emojibase-data@[^/]+/;
  window.fetch = (url, ...rest) => own(String(url).replace(remote, "/emojibase"), ...rest);
}`;
const CHROME = `http://127.0.0.1:${process.env.CDP_PORT ?? 9222}`;
const TYPES = { ".mjs": "text/javascript", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css" };
// La feuille de ReUI attend la police de son site et n'en nomme aucune : sans elle, la notre doit retomber au meme endroit.
const FONTS = "<style>:root{--font-sans:initial;--font-heading:initial}</style>";
const page = (side) => `<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="/css/${side === "react" ? "react" : "rust"}.css">${side === "react" ? "" : FONTS}</head><body class="style-nova"><script type="module">${side === "react"
    ? `import { mount } from "/react.browser.mjs"; mount(location.hash.slice(1));`
    : `import init from "/wasm/bench.js"; await init();`}; window.ready = true;</script></body></html>`;

/** Sert /react et /rust : l'exemple a monter est donne par l'ancre. */
export async function serve() {
  const cache = new Map();
  const server = createServer((req, res) => {
    const path = new URL(req.url, "http://x").pathname;
    if (path === "/react" || path === "/rust") return res.writeHead(200, { "content-type": "text/html" }).end(page(path.slice(1)));
    try {
      if (!cache.has(path)) cache.set(path, readFileSync(path.startsWith("/emojibase/") ? join(EMOJIS, path.slice(11)) : join(OUT, path)));
      res.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream", "cache-control": "max-age=3600" }).end(cache.get(path));
    } catch { res.writeHead(404).end(); }
  });
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  return { origin: `http://127.0.0.1:${server.address().port}`, close: () => { server.closeAllConnections(); server.close(); } };
}

/** Un onglet dont chaque nouveau document recoit `window.bench = script(...args)`. */
export async function tab(script, ...args) {
  const target = await (await fetch(`${CHROME}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, ko) => { ws.onopen = ok; ws.onerror = ko; });
  const pending = new Map(); let seq = 0; const errors = [];
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.ko(new Error(m.error.message)) : p.ok(m.result); }
    else if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    else if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
  };
  const cdp = (method, params = {}) => new Promise((ok, ko) => { pending.set(++seq, { ok, ko }); ws.send(JSON.stringify({ id: seq, method, params })); });
  const run = async (expression) => {
    const r = await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? "evaluation");
    return r.result.value;
  };
  await cdp("Page.bringToFront"); await cdp("Page.enable"); await cdp("Runtime.enable"); await cdp("Network.enable");
  await cdp("Network.setBlockedURLs", { urls: ["https://*"] });
  await cdp("Emulation.setLocaleOverride", { locale: "en-US" });
  await cdp("Emulation.setDeviceMetricsOverride", { width: 1280, height: 900, deviceScaleFactor: 1, mobile: false });
  await cdp("Emulation.setFocusEmulationEnabled", { enabled: true });
  // La page n'est jamais rechargee a chaud : chaque exemple repart d'un document neuf.
  await cdp("Page.addScriptToEvaluateOnNewDocument", { source: `${CLOCK};${EMOJI_PAGE};window.bench = (${script})(...${JSON.stringify(args)})` });
  const load = async (url, tries = 2) => {
    await cdp("Page.navigate", { url: "about:blank" });
    await cdp("Page.navigate", { url });
    const ready = () => run("window.ready === true").catch(() => false), limit = Date.now() + 30_000;
    while (!(await ready())) {
      // Une machine chargee peut faire attendre une page : elle est redemandee avant d'abandonner.
      if (Date.now() > limit) { if (tries) return load(url, tries - 1); throw new Error(`page jamais prete : ${url}`); }
      await new Promise((ok) => setTimeout(ok, 10));
    }
  };
  return { cdp, run, load, errors, close: async () => { await fetch(`${CHROME}/json/close/${target.id}`); ws.close(); } };
}

export const KEYS = { ArrowRight: 39, ArrowLeft: 37, ArrowDown: 40, ArrowUp: 38, Home: 36, End: 35, " ": 32, PageUp: 33, PageDown: 34, Delete: 46, F2: 113, Enter: 13, Escape: 27, Tab: 9, Backspace: 8 };
export async function press(cdp, key) {
  const [, ctrl, alt, shift, name] = key.match(/^(Ctrl\+)?(Alt\+)?(Shift\+)?(.+)$/s);
  key = name;
  const letter = key.length === 1 && key !== " ";
  const event = { modifiers: (shift ? 8 : 0) + (ctrl ? 2 : 0) + (alt ? 1 : 0), key, code: key === " " ? "Space" : letter ? `Key${key.toUpperCase()}` : key, windowsVirtualKeyCode: KEYS[key] ?? key.toUpperCase().charCodeAt(0) };
  const text = ctrl ? {} : key === " " || letter ? { text: key } : key === "Enter" ? { text: "\r" } : {};
  await cdp("Input.dispatchKeyEvent", { ...event, type: "keyDown", ...text });
  await cdp("Input.dispatchKeyEvent", { ...event, type: "keyUp" });
}

/** Fonctions communes executees dans la page : attente de la fin des animations et releve du document. */
export function page_tools() {
  const frame = () => new Promise((ok) => requestAnimationFrame(() => ok()));
  const settle = async () => {
    for (let i = 0; i < 4; i++) await frame();
    const finite = document.getAnimations().filter((a) => Number.isFinite(a.effect?.getComputedTiming().endTime));
    await Promise.race([Promise.allSettled(finite.map((a) => a.finished)), new Promise((ok) => setTimeout(ok, 1500))]);
    // Une fleche du clavier fait defiler la page en douceur : on attend qu'elle s'arrete.
    for (let at = NaN, tries = 0; at !== scrollY && tries < 30; tries++) { at = scrollY; for (let i = 0; i < 4; i++) await frame(); }
  };
  // `useId` devient le nom de l'exemple (c-stepper-28) dans le portage.
  // Les identifiants generes different forcement : on les numerote dans l'ordre du document, references comprises.
  const random = (v) => /^rustui-|^reui-|^DndLiveRegion-|^DndDescribedBy-|^base-ui-|^_r_|^«|^:r|^radix-|^c-[a-z-]+-\d+(?:-|$)/.test(v);
  const root = () => document.body.querySelector(':scope > div[style="display: contents;"]');
  const snapshot = () => {
    const names = new Map();
    // L'exemple d'abord, puis les surfaces ajoutees a la fin de <body>.
    const tops = [root(), ...[...document.body.children].filter((el) => el !== root())].filter((el) => el && !/^(SCRIPT|LINK|STYLE)$/.test(el.tagName));
    for (const top of tops) for (const el of [top, ...top.querySelectorAll("[id]")]) if (el.id && random(el.id)) names.set(el.id, `#${names.size}`);
    const ref = (v) => v.split(" ").map((x) => names.get(x) ?? (random(x) ? "#absent" : x)).join(" ");
    const lines = [];
    const attributes = (el, here) => {
      const attrs = [];
      for (const { name, value } of el.attributes) {
        if (name === "checked" || name === "selected" || (name === "value" && "value" in el && el.tagName !== "OPTION")) continue;
        if (name === "class" && !value.trim()) continue;
        if (name === "style") { // Une surface masquee (display: none) n'a pas de position : celle que Base UI y laisse parfois ne se voit pas.
          const css = el.style.cssText.split(";").map((s) => s.trim()).filter((s) => s && !(el.hidden && /^(transform|--transform-origin):/.test(s)));
          if (css.length) attrs.push(`style=${css.sort().join(";")}`);
          continue;
        }
        attrs.push(`${name}=${name === "class" ? value.split(/\s+/).filter(Boolean).sort().join(" ") : /^(id|for|data-id|data-rootownerid|aria-(controls|labelledby|describedby|owns|activedescendant))$/.test(name) ? ref(value) : value.replace(/url\(#([^)]+)\)/g, (all, id) => (random(id) ? `url(${names.get(id) ?? "#absent"})` : all))}`);
      }
      if (el.matches("input,select,textarea")) attrs.push(`.value=${el.value}`, `.checked=${el.checked}`, `.indeterminate=${el.indeterminate}`);
      if (el === document.activeElement && el !== document.body) attrs.push(".focus");
      if (el.scrollTop) attrs.push(`.scrollTop=${Math.round(el.scrollTop)}`);
      for (const a of attrs.sort()) lines.push(`${here} ${a}`);
    };
    const walk = (node, path) => {
      const ranks = {};
      for (const el of node.childNodes) {
        // Les zones d'annonce ajoutent un caractere invisible pendant 200 ms.
        if (el.nodeType === 3) { const text = el.data.replaceAll("\u2060", ""); if (text) lines.push(`${path} texte ${text}`); continue; }
        if (el.nodeType !== 1 || /^(SCRIPT|LINK|STYLE)$/.test(el.tagName)) continue;
        const label = `${el.tagName.toLowerCase()}${el.dataset.slot ? `[${el.dataset.slot}]` : ""}`;
        // Le rang parmi les voisins semblables : un focus pose sur le mauvais element doit se voir.
        const rank = (ranks[label] = (ranks[label] ?? 0) + 1);
        const here = `${path}/${label}${rank > 1 ? `:${rank}` : ""}`;
        lines.push(here);
        attributes(el, here);
        walk(el, here);
      }
    };
    attributes(document.documentElement, "html");
    attributes(document.body, "body");
    tops.forEach((top, i) => {
      const here = top === root() ? "" : `~${top.tagName.toLowerCase()}${i}`;
      lines.push(here || "racine");
      attributes(top, here || "racine");
      walk(top, here);
    });
    return lines;
  };
  return { frame, settle, snapshot, root };
}
