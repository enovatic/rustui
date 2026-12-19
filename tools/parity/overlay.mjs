// Ouvre menus et fenetres des exemples React et Leptos, puis compare DOM, focus, position et pixels a chaque etape.
//   node overlay.mjs [filtre-regex] [--details N] [--react-only] [--no-pixels]
// Prerequis : Chrome lance par .tools/rea-browser.ps1 ; behavior.sh compile les deux cotes.
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, page_tools, press, serve, tab } from "./chrome.mjs";
import { stopClock } from "./clock.mjs";
import { difference } from "./png.mjs";

const args = process.argv.slice(2);
const at = args.indexOf("--details");
const details = at >= 0 ? Number(args[at + 1]) : 10;
// Les exemples sont poses en haut de la page ; `--offset` les descend, pour les surfaces qui couvrent leur declencheur.
const offsetAt = args.indexOf("--offset"), offset = offsetAt >= 0 ? Number(args[offsetAt + 1]) : 0;
const reactOnly = args.includes("--react-only"), pixels = !args.includes("--no-pixels");
const filter = new RegExp(args[0] && !args[0].startsWith("--") ? args[0] : ".");
// Declencheurs, par geste d'ouverture.
const CLICK = "[data-slot=dropdown-menu-trigger],[data-slot=menubar-trigger],[data-slot=popover-trigger],[data-slot=dialog-trigger],[data-slot=alert-dialog-trigger],[data-slot=sheet-trigger],[data-slot=drawer-trigger],[data-slot=select-trigger],[data-slot=combobox-trigger],[role=combobox],[data-slot=navigation-menu-trigger],[data-slot=color-picker-trigger],[data-slot=color-picker-input-trigger],[data-slot=color-picker-format-trigger],[data-slot=time-picker-trigger],[data-slot=time-picker-input-trigger]";
const HOVER = "[data-slot=tooltip-trigger],[data-slot=hover-card-trigger]";
const CONTEXT = "[data-slot=context-menu-trigger]";
// Sous un pointeur immobile, Chrome ne recalcule pas toujours le survol apres la fermeture du menu.
const STILL = "c-data-grid-16";
// Cet exemple simule un serveur qui repond en 500 ms : le releve attend la reponse.
const SERVER = "c-data-grid-34";
// Le cascader annonce le nombre de resultats 150 ms apres la derniere frappe.
const DEBOUNCED = /^c-(cascader|filters)-/;
const html = JSON.parse(readFileSync(join(OUT, reactOnly ? "react.json" : "leptos.json"), "utf8"));
// Une palette s'ouvre depuis un bouton ordinaire.
const SLOT = /data-slot="(dropdown-menu|menubar|popover|dialog|alert-dialog|sheet|drawer|select|combobox|navigation-menu|tooltip|hover-card|context-menu|color-picker|color-picker-input|color-picker-format|time-picker|time-picker-input)-trigger"|role="combobox"/;
const isPalette = (id) => id.startsWith("c-command-");
const fixtures = readdirSync(join(import.meta.dirname, "fixtures")).map((f) => f.replace(/\.tsx$/, "")).filter((id) => filter.test(id));
const ids = [...Object.keys(html).filter((id) => filter.test(id) && (SLOT.test(html[id]) || isPalette(id))), ...fixtures];

function bench(CLICK, HOVER, CONTEXT, tools, noon) {
  // Deux exemples affichent l'heure : elle est arretee pour que les deux cotes montrent la meme.
  if (/^#c-(hover-card-7|popover-9)$/.test(location.hash)) {
    (0, eval)(noon);
  }
  let stale = [];
  const { settle, snapshot, root } = new Function(`return (${tools})()`)();
  const visible = (el) => el.checkVisibility() && el.getBoundingClientRect().width > 0;
  if (location.hash.startsWith("#c-command-")) CLICK += ",[data-slot=button]";
  const triggers = () => [...root().querySelectorAll(`${CLICK},${HOVER},${CONTEXT}`)].filter(visible);
  const ITEMS = "[role^=menuitem],[role=option]";
  const items = () => [...document.querySelectorAll(ITEMS)].filter((el) => visible(el) && el.getAttribute("aria-disabled") !== "true" && (el.dataset.disabled ?? "false") === "false");
  const center = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return [Math.round(r.x + r.width / 2), Math.round(r.y + r.height / 2)]; };
  return {
    settle, snapshot,
    // Avant une capture : fige les animations sans fin, et corrige `aria-expanded` (voir plus bas), qui colore le bouton.
    freeze: async () => {
      // Le portage repasse par le meme etat : apres une transition, Chrome ne lisse pas l'icone tout a fait pareil.
      const right = document.querySelectorAll(":is([data-slot=dropdown-menu-trigger], [data-slot=menubar-trigger], [data-slot=color-picker-format-trigger])[data-popup-open][aria-expanded=true]");
      for (const el of right) el.setAttribute("aria-expanded", "false");
      if (right.length) await settle();
      stale = [...document.querySelectorAll("[data-popup-open][aria-expanded=false]")];
      for (const el of stale) el.setAttribute("aria-expanded", "true");
      if (stale.length) await settle();
      if (right.length) stale = [];
      for (const a of document.getAnimations()) if (!Number.isFinite(a.effect?.getComputedTiming().endTime)) { a.pause(); a.currentTime = 0; }
      return stale.length;
    },
    thaw: () => { for (const el of stale) el.setAttribute("aria-expanded", "false"); },
    triggers: () => triggers().map((el) => ({
      // Une infobulle posee sur un bouton de menu se teste comme un menu.
      kind: el.matches(CONTEXT) ? "context" : el.matches(CLICK) ? (el.matches("input") ? "input" : el.matches("[data-slot=navigation-menu-trigger]") ? "nav" : "click") : "hover",
      slot: el.dataset.slot ?? el.getAttribute("role"),
      off: el.matches(":disabled,[aria-disabled=true],[data-disabled]"),
      stop: el.tabIndex >= 0,
    })),
    point: (i) => { const el = triggers()[i]; el?.scrollIntoView({ block: "center" }); return center(el); },
    focus: (i) => triggers()[i]?.focus(),
    items: () => items().length,
    item: (i) => center(items()[i]),
    // Sans rien d'autre a atteindre, Chrome rend ou non le focus a la page selon le moment : un bouton de chaque cote l'evite.
    edges: () => { for (const place of ["prepend", "append"]) { const edge = document.createElement("button"); edge.style.cssText = "position: fixed; top: 0; right: 0"; document.body[place](edge); } },
    link: () => center([...document.querySelectorAll("[data-base-ui-portal] [data-slot=navigation-menu-link]")].at(-1)),
    slot: (name) => center([...document.querySelectorAll(`[data-slot=${name}]`)].find(visible)),
    // Point de prise d'un tiroir : la poignee a la souris, le corps du tiroir du dessus au doigt.
    grip: (name) => { const all = [...document.querySelectorAll(`[data-slot=drawer-${name}]`)].filter(visible); const top = all.at(-1); return top && { at: center(top), away: top.closest("[data-slot=drawer-popup]").dataset.swipeDirection, size: [innerWidth, innerHeight] }; },
    nested: () => center(document.querySelector("[data-slot=drawer-popup] [data-slot=drawer-trigger]")),
    submenu: () => center(document.querySelector("[data-slot$=-sub-trigger]")),
  };
}

const server = await serve();
const chrome = await tab(bench, CLICK, HOVER, CONTEXT, String(page_tools), stopClock(1757253909000));
const { cdp, run, load, errors } = chrome;
const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));
const mouse = (type, [x, y], button = "none") => cdp("Input.dispatchMouseEvent", { type, x, y, button, clickCount: type === "mouseMoved" ? 0 : 1 });
const click = async (p, button = "left") => { await mouse("mouseMoved", p); await mouse("mousePressed", p, button); await mouse("mouseReleased", p, button); };
const AWAY = [1270, 890];

// Un geste a des instants imposes : la vitesse mesuree par la page ne depend pas de la machine.
const TOWARDS = { down: [0, 1], up: [0, -1], left: [-1, 0], right: [1, 0] };
async function swipe(grip, finger, distances, { step = 16, pause = 0, during } = {}) {
  const [dx, dy] = TOWARDS[grip.away], start = Date.now() / 1000;
  const at = (d) => [Math.min(Math.max(grip.at[0] + dx * d, 1), grip.size[0] - 1), Math.min(Math.max(grip.at[1] + dy * d, 1), grip.size[1] - 1)];
  const send = (type, d, i) => {
    const [x, y] = at(d), timestamp = start + (i * step + (type === "end" ? pause : 0)) / 1000;
    if (finger) return cdp("Input.dispatchTouchEvent", { type: { start: "touchStart", move: "touchMove", end: "touchEnd" }[type], touchPoints: type === "end" ? [] : [{ x, y }], timestamp });
    return cdp("Input.dispatchMouseEvent", { type: { start: "mousePressed", move: "mouseMoved", end: "mouseReleased" }[type], x, y, button: "left", buttons: type === "end" ? 0 : 1, clickCount: 1, timestamp });
  };
  if (!finger) await mouse("mouseMoved", at(0));
  await send("start", 0, 0);
  for (const [i, d] of distances.entries()) await send("move", d, i + 1);
  await during?.();
  await send("end", distances.at(-1) ?? 0, distances.length + 1);
}
const path = (to, n = 6) => Array.from({ length: n }, (_, i) => Math.round((to * (i + 1)) / n));
// Gestes joues sur chaque tiroir : distance, pas entre deux positions (ms), arret avant de relacher (ms).
const GESTURES = [
  ["court et lent", path(60), { step: 120, pause: 200 }], ["court et vif", path(90, 3), { step: 16 }], ["long et lent", path(400), { step: 200, pause: 200 }],
  ["vers l'interieur", path(-120), { step: 60, pause: 200 }], ["aller-retour", [...path(200), ...path(200).reverse()], { step: 60, pause: 200 }], ["vif vers l'interieur", path(-90, 3), { step: 16 }],
];

async function play(side, id) {
  errors.length = 0;
  const steps = [];
  const url = `${server.origin}/${side}#${id}`;
  let shots = 0;
  const record = async (name, shot = false) => {
    if (id === SERVER) await wait(700);
    else if (DEBOUNCED.test(id)) await wait(id.startsWith("c-filters-") ? 500 : 200);
    await run("bench.settle()");
    const step = { name, lines: await run("bench.snapshot()") };
    // Une animation sans fin (point qui clignote) serait photographiee a un instant quelconque.
    if (shot && pixels && shots++ < 4) {
      const fixed = await run("bench.freeze()");
      step.png = (await cdp("Page.captureScreenshot", { format: "png" })).data;
      if (fixed) await run("bench.thaw()");
    }
    steps.push(step);
  };
  const open = async () => { await load(url); if (offset) await run(`document.body.style.paddingTop = "${offset}px"`); await mouse("mouseMoved", AWAY); await run("bench.settle()"); };
  await open();
  await record("montage");
  const triggers = await run("bench.triggers()");
  const seen = {};
  // Barre de navigation : contenu atteint a la souris, clic bref ou patient, parcours au clavier.
  const navigation = async (i, n, p) => {
    // Un Tab qui sort du document rend le focus au navigateur un peu plus tard : le releve attend ce passage.
    const keys = async (...list) => { await open(); await run("bench.edges()"); await run(`bench.focus(${i})`); for (const [j, k] of list.entries()) { await press(cdp, k); if (k.endsWith("Tab")) await wait(100); await record(`${n} ${list.slice(0, j + 1).join(" ")}`); } };
    await open();
    await mouse("mouseMoved", p); await wait(150); await run("bench.settle()");
    for (let y = 4; y <= 40; y += 4) { await mouse("mouseMoved", [p[0], p[1] + y]); await wait(10); }
    await record(`${n} vers le contenu`);
    await mouse("mouseMoved", AWAY); await wait(450);
    await record(`${n} sortie du contenu`);
    await open();
    await mouse("mouseMoved", p); await wait(150); await click(p); await record(`${n} clic bref`);
    await wait(600); await click(p); await record(`${n} clic patient`);
    await open();
    await click(p); await record(`${n} clic`); await mouse("mouseMoved", AWAY); await wait(300); await record(`${n} sortie apres clic`);
    await click(AWAY); await record(`${n} clic dehors`);
    await keys("Enter", "ArrowDown", "ArrowRight", "ArrowUp", "Escape");
    await keys("ArrowDown", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab");
    await keys(" ", "Shift+Tab", "Shift+Tab");
    await keys("ArrowRight", "Enter", "Escape", "ArrowRight", "ArrowRight", "ArrowLeft", "End");
    await keys("Tab");
    await open();
    await click(p); await run("bench.settle()");
    const link = await run("bench.link()");
    if (link) { await click(link); await record(`${n} lien`); }
  };
  for (let i = 0; i < triggers.length; i++) {
    const t = triggers[i];
    // Les premiers de chaque sorte suffisent : les exemples repetent souvent le meme declencheur.
    if ((seen[t.slot] = (seen[t.slot] ?? 0) + 1) > 3) continue;
    const n = `${i + 1}:${t.slot}`;
    if (i) await open();
    const p = await run(`bench.point(${i})`);
    if (!p) continue;
    if (t.kind === "hover" || t.kind === "nav") {
      await mouse("mouseMoved", p); await wait(t.kind === "nav" ? 150 : 750);
      await record(`${n} survol`, true);
      if (t.kind === "nav" && triggers[i + 1]?.kind === "nav") {
        await mouse("mouseMoved", await run(`bench.point(${i + 1})`)); await wait(150);
        await record(`${n} voisin`, true);
      }
      await mouse("mouseMoved", AWAY); await wait(450);
      await record(`${n} sortie`);
      if (t.kind === "nav") { await navigation(i, n, p); continue; }
      if (!t.stop) continue;
      await run(`bench.focus(${i})`); await wait(150);
      await record(`${n} focus`);
      await press(cdp, "Escape");
      await record(`${n} Echap`);
      continue;
    }
    if (t.off) { await click(p); await record(`${n} clic inactif`); continue; }
    const key = async (...keys) => { for (const k of keys) { await press(cdp, k); await record(`${n} ${k}`); } };
    await click(p, t.kind === "context" ? "right" : "left");
    // Un tiroir traverse le pointeur en entrant : sans mouvement, Chrome laisse parfois survole un bouton deja parti.
    if (t.slot === "drawer-trigger") { await run("bench.settle()"); await mouse("mouseMoved", [p[0] + 1, p[1]]); }
    await record(`${n} clic`, true);
    const list = await run("bench.items()");
    if (list) {
      await key("ArrowDown", "ArrowDown", "ArrowUp", "End", "ArrowDown", "Home");
      if (t.kind !== "input") await key("s");
      if (isPalette(id) && t.kind !== "input") await key("e", "Backspace", "ArrowDown", "Backspace", "End", "z", "q");
      const sub = await run("bench.submenu()");
      if (sub) {
        await mouse("mouseMoved", sub); await wait(350);
        await record(`${n} sous-menu survol`, true);
        await key("ArrowRight", "ArrowDown", "ArrowLeft");
        // Sous un pointeur immobile, Chrome signale la sortie de l'element pendant ou apres la fermeture : React et le
        // portage y perdent alors parfois le focus, selon l'instant.
        await mouse("mouseMoved", AWAY);
      }
    } else await key("Tab", "Tab");
    await key("Escape");
    if (t.slot === "drawer-trigger") {
      const start = async () => { await open(); await click(p); await run("bench.settle()"); };
      for (const [tool, part] of [["souris", "swipe-handle"], ["doigt", "header"]]) for (const [name, distances, timing] of GESTURES) {
        if (tool === "doigt") await cdp("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
        await start();
        const grip = await run(`bench.grip("${part}")`);
        if (grip) {
          await swipe(grip, tool === "doigt", distances, { ...timing, during: () => record(`${n} ${tool} ${name}, en cours`) });
          // La sortie est en cours : sa duree, tiree de la vitesse du geste, se lit dans les styles.
          await run("new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(ok)))");
          steps.push({ name: `${n} ${tool} ${name}, relache`, lines: await run("bench.snapshot()") });
          await record(`${n} ${tool} ${name}`);
          const again = await run(`bench.grip("${part}")`);
          if (again) { await swipe(again, tool === "doigt", path(-200), { step: 100, pause: 200 }); await record(`${n} ${tool} ${name}, puis retour`); await swipe(again, tool === "doigt", path(500), { step: 200, pause: 200 }); await record(`${n} ${tool} ${name}, puis sortie lente`); }
        }
        if (tool === "doigt") await cdp("Emulation.setTouchEmulationEnabled", { enabled: false });
      }
      await start();
      const inner = await run("bench.nested()");
      if (inner) {
        await click(inner); await record(`${n} tiroir imbrique`, true);
        const grip = await run(`bench.grip("swipe-handle")`);
        await swipe(grip, false, path(60), { step: 60, pause: 200, during: () => record(`${n} tiroir imbrique glisse, en cours`) });
        await record(`${n} tiroir imbrique glisse`);
        await swipe(grip, false, path(300), { step: 60, pause: 200 });
        await record(`${n} tiroir imbrique referme`);
        await click(inner); await run("bench.settle()"); await press(cdp, "Escape"); await record(`${n} tiroir imbrique Echap`);
        await click(inner); await run("bench.settle()"); await click([640, 20]); await record(`${n} tiroir imbrique dehors`);
      }
    }
    if (t.kind === "context") continue;
    await open();
    if (!t.stop) continue;
    await run(`bench.focus(${i})`);
    await key(t.slot === "select-trigger" || t.slot === "dropdown-menu-trigger" || t.kind === "input" ? "ArrowDown" : "Enter");
    if (list) await key("ArrowDown", "Enter");
    else await key("Escape");
    if (!list) { await click(p); await wait(50); await click([4, 4]); await record(`${n} clic dehors`); continue; }
    await open();
    await click(p); await run("bench.settle()");
    const item = await run("bench.item(1)") ?? await run("bench.item(0)");
    // Un sous-menu s'ouvre 100 ms apres l'arrivee du pointeur.
    if (item) { await mouse("mouseMoved", item); await wait(200); await record(`${n} survol element`); await click(item); if (id === STILL) await mouse("mouseMoved", item); await record(`${n} choix`); }
    await click(p); await run("bench.settle()"); await click(AWAY); await record(`${n} clic dehors`);
    if (t.kind !== "input") continue;
    // Recherche, choix d'un resultat, recherche sans resultat, puis effacement.
    await open();
    await run(`bench.focus(${i})`);
    await key("e", "ArrowDown", "Enter", "x", "q", "Backspace", "Backspace", "Escape", "Backspace", "ArrowLeft", "ArrowLeft", "Delete");
    for (const slot of ["combobox-chip-remove", "combobox-clear"]) {
      await open();
      const there = async () => run(`bench.slot("${slot}")`);
      if (!(await there())) { await run(`bench.focus(${i})`); for (const k of ["e", "ArrowDown", "Enter", "Escape"]) await press(cdp, k); await run("bench.settle()"); }
      const at = await there();
      if (at) { await click(at); await record(`${n} ${slot}`); }
    }
  }
  return { steps, errors: [...new Set(errors)].map((e) => e.slice(0, 300)) };
}

// L'original ne change pas : ses releves sont gardes entre deux passages (supprimer overlay-react pour les refaire).
const cacheDir = join(OUT, offset ? `overlay-react-${offset}` : "overlay-react");
mkdirSync(cacheDir, { recursive: true });
async function reference(id) {
  const path = join(cacheDir, `${id}.json`);
  if (existsSync(path)) return JSON.parse(readFileSync(path, "utf8"));
  const r = await play("react", id);
  writeFileSync(path, JSON.stringify(r));
  return r;
}

// Base UI 1.5.0 laisse `aria-expanded=false` sur le bouton d'un menu ouvert (defaut reconnu a son code, qui vise `open`).
// Le portage annonce l'etat reel : l'ecart est compte a part.
let expanded = 0, stale = 0;
// cmdk 1.1.1 designe l'element choisi avant la frappe : la bonne valeur est celle de l'option selectionnee.
const ACTIVE = /^(.*\[command-(?:input|list)\]) aria-activedescendant=/;
const palette = (lines) => {
  if (!lines.some((l) => / cmdk-root=$/.test(l))) return lines;
  const option = lines.find((l) => /\[command-item\](:\d+)? aria-selected=true$/.test(l))?.replace(/ aria-selected=true$/, "");
  const id = option && lines.find((l) => l.startsWith(`${option} id=`))?.slice(option.length + 4);
  const others = lines.filter((l) => !ACTIVE.test(l));
  const fixed = others.flatMap((l) => (id && /\[command-(input|list)\]$/.test(l) ? [l, `${l} aria-activedescendant=${id}`] : [l]));
  if ([...fixed].sort().join("\n") === [...lines].sort().join("\n")) return lines;
  stale++;
  return fixed;
};
// Une liste fermee gardee dans la page (`hidden`) n'est pas affichee : sa position ne compte pas.
// Une mesure prise pendant une animation d'echelle varie a la huitieme decimale.
// Les regles de filtre ajoutees portent un identifiant genere, different des deux cotes.
const shown = (lines) => lines.map((l) => l.replace(/(?:_r_\w+_|rustui|reui)-?(f\d+)\b/g, "$1")).map((l) => l.replace(/(\d+\.\d{5})\d+%/g, "$1%")).map((l) => l.replace(/(--drawer-swipe-strength: )([\d.]+)/, (_, name, value) => name + Number(value).toFixed(1))).map((l) => (/ style=.*opacity: 0;pointer-events: none;position: absolute/.test(l) ? l.replace(/(style=|;)--transform-origin: [^;]*;?/, "$1").replace(/;transform: [^;]*/, "") : l));
// Ces exemples donnent au champ masque, sans nom et donc jamais envoye, un texte de recherche ; le portage y met la valeur.
const WORDY = new Set(["c-combobox-22", "c-combobox-27", "c-combobox-28"]);
const unnamed = (id, lines) => (WORDY.has(id) ? lines.filter((l) => !/^\/[^~]*\/input \.value=/.test(l)) : lines);
const corrected = (lines) => palette(shown(lines)).map((l) => {
  const at = l.match(/^(.*\[(?:dropdown-menu|menubar|color-picker-format|time-picker|time-picker-input)-trigger\](?::\d+)?) aria-expanded=false$/)?.[1];
  if (!at || !lines.includes(`${at} data-popup-open=`)) return l;
  expanded++;
  return `${at} aria-expanded=true`;
});

// Entre deux captures de la meme page, Chrome change parfois quelques pixels d'un niveau sur 255.
const NOISE = { count: 20, max: 1 };
const alike = (a, b) => {
  if (!b || a === b) return a === b;
  const d = difference(Buffer.from(a, "base64"), Buffer.from(b, "base64"));
  return d.count <= NOISE.count && d.max <= NOISE.max;
};

// D'une fois sur l'autre, Chrome lisse aussi autrement une icone qui vient de bouger, jusqu'a une dizaine de niveaux.
// Une capture differente est donc refaite, deux fois au plus, et le nombre d'exemples rejoues est annonce.
const replayed = [];
const settled = async (id, react, rust) => {
  const wrong = () => react.steps.flatMap(({ png }, i) => (png && !alike(png, rust.steps[i]?.png) ? [i] : []));
  for (let tries = 0; tries < 2 && wrong().length; tries++) {
    if (!tries) replayed.push(id);
    const again = await play("rust", id);
    for (const i of wrong()) if (rust.steps[i] && alike(react.steps[i].png, again.steps[i]?.png)) rust.steps[i].png = again.steps[i].png;
  }
  return rust;
};

const bad = {}, thrown = {}; let same = 0, total = 0, shots = 0, sameShots = 0;
rmSync(join(OUT, "overlay"), { recursive: true, force: true }); mkdirSync(join(OUT, "overlay"), { recursive: true });
for (const id of ids) {
  if (reactOnly) { const r = await reference(id); console.log(id, r.steps.length, r.errors[0]?.slice(0, 120) ?? ""); continue; }
  const react = await reference(id), rust = await settled(id, react, await play("rust", id));
  const unexpected = rust.errors.filter((e) => !react.errors.includes(e));
  if (unexpected.length) thrown[id] = unexpected;
  const out = [];
  if (react.steps.length !== rust.steps.length) out.push(["nombre d'etapes", `${react.steps.length} / ${rust.steps.length}`]);
  react.steps.forEach(({ name, lines, png }, i) => {
    const a = unnamed(id, corrected(lines));
    const b = unnamed(id, shown(rust.steps[i]?.lines ?? []));
    total++;
    const missing = a.filter((l) => !b.includes(l)), extra = b.filter((l) => !a.includes(l));
    // L'ordre des attributs d'un meme element ne compte pas.
    if (isPalette(id)) { a.sort(); b.sort(); }
    if (a.join("\n") !== b.join("\n")) out.push([name, ...(missing.length || extra.length ? [] : ["ordre different"]), ...missing.slice(0, 12).map((l) => `- ${l}`), ...extra.slice(0, 12).map((l) => `+ ${l}`)]);
    else same++;
    if (png) {
      shots++;
      if (alike(png, rust.steps[i]?.png)) sameShots++;
      else {
        out.push([`${name} (pixels)`, "image differente"]);
        for (const [side, data] of [["react", png], ["rust", rust.steps[i]?.png]]) if (data) writeFileSync(join(OUT, "overlay", `${id}.${i}.${side}.png`), Buffer.from(data, "base64"));
      }
    }
  });
  // Les releves fautifs restent sur le disque pour etre relus a cote de ceux de React.
  if (out.length) { bad[id] = out; writeFileSync(join(OUT, "overlay", `${id}.json`), JSON.stringify({ ...rust, steps: rust.steps.map(({ name, lines }) => ({ name, lines })) })); }
}
await chrome.close(); server.close();
if (!reactOnly) {
  writeFileSync(join(OUT, "overlay.json"), JSON.stringify({ tested: ids, bad, thrown, replayed }, null, 1));
  console.log(`${ids.length - Object.keys(bad).length}/${ids.length} exemples a surfaces identiques (${same}/${total} etapes, ${sameShots}/${shots} captures) ; ${Object.keys(thrown).length} avec erreurs console`);
  if (replayed.length) console.log(`${replayed.length} exemples rejoues pour une capture differente : ${replayed.join(" ")}`);
  if (expanded) console.log(`${expanded} etapes ou React annonce a tort un menu ouvert comme ferme`);
  if (stale) console.log(`${stale} etapes ou React designe un element qui n'est plus selectionne`);
  for (const [id, steps] of Object.entries(bad).slice(0, details)) console.log(`\n${id}\n  ${steps[0].map((l) => l.replace(/(\/[^ /]+)+(\/[^ /]+\/[^ /]+)(?= )/, "…$2").slice(0, 260)).join("\n  ")}${steps.length > 1 ? `\n  … ${steps.length - 1} autre(s) : ${steps.slice(1, 12).map((s) => s[0]).join(" | ")}` : ""}`);
  for (const [id, e] of Object.entries(thrown).slice(0, 5)) console.log("erreur", id, e[0]);
  process.exitCode = Object.keys(bad).length ? 1 : 0;
}
