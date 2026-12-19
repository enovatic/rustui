// Compare image par image le mouvement des carrousels, React et Leptos, sous une horloge simulee.
//   node carousel-motion.mjs [filtre-regex sur l'exemple] [--runs N] [--steps N]
// Un geste reel depend du nombre d'images que la machine affiche entre deux evenements. Ici les deux cotes recoivent
// exactement la meme suite, tiree d'une graine : images, appuis, deplacements, boutons, fleches, minuteries.
// Prerequis : ceux de gesture.mjs.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, serve, tab } from "./chrome.mjs";

const args = process.argv.slice(2);
const option = (name, or) => (args.includes(name) ? Number(args[args.indexOf(name) + 1]) : or);
const runs = option("--runs", 12), steps = option("--steps", 400);
const filter = new RegExp(args[0] && !args[0].startsWith("--") ? args[0] : ".");
const ids = Object.keys(JSON.parse(readFileSync(join(OUT, "leptos.json"), "utf8"))).filter((id) => /^c-carousel-/.test(id) && filter.test(id));

/** Installe l'horloge avant tout autre script de la page. */
function motion() {
  let now = 1000, next = 1_000_000;
  const frames = new Map(), timers = new Map(), stamps = new WeakMap();
  const real = { setTimeout: window.setTimeout.bind(window), clearTimeout: window.clearTimeout.bind(window), stamp: Object.getOwnPropertyDescriptor(Event.prototype, "timeStamp").get };
  window.requestAnimationFrame = (f) => (frames.set(++next, f), next);
  window.cancelAnimationFrame = (id) => frames.delete(id);
  // Les attentes d'un instant gardent leur cours : le chargement de la page en depend.
  window.setTimeout = (f, ms = 0, ...a) => (ms < 100 ? real.setTimeout(f, ms, ...a) : (timers.set(++next, [now + ms, f, a]), next));
  window.clearTimeout = (id) => (timers.delete(id) ? undefined : real.clearTimeout(id));
  Object.defineProperty(Event.prototype, "timeStamp", { configurable: true, get() { return stamps.get(this) ?? real.stamp.call(this); } });
  const breathe = () => new Promise((ok) => { const c = new MessageChannel(); c.port1.onmessage = () => ok(); c.port2.postMessage(0); });
  const rest = async () => { for (let i = 0; i < 4; i++) await breathe(); };
  const zones = () => [...document.querySelectorAll("[data-slot=carousel-content]")];
  const read = () => zones().map((zone) => [zone.firstElementChild, ...zone.querySelectorAll("[data-slot=carousel-item]")].map((el) => el.style.transform.replace(/translate3d|px/g, "")).filter(Boolean).join(" ")).join(" / ") + " | " + [...document.querySelectorAll("button")].map((b) => (b.disabled ? 0 : b.className.includes("bg-primary w-4") ? 2 : 1)).join("");
  return async (seed, steps) => {
    const random = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
    const between = (a, b) => a + random() * (b - a), whole = (a, b) => Math.round(between(a, b));
    const send = async (el, ev) => { stamps.set(ev, now); el.dispatchEvent(ev); await rest(); };
    const tick = async (ms) => {
      now += ms;
      for (const [id, [at, f, a]] of [...timers].sort((a, b) => a[1][0] - b[1][0])) if (at <= now && timers.delete(id)) { f(...a); await rest(); }
      const due = [...frames.values()]; frames.clear();
      for (const f of due) f(now);
      await rest();
    };
    for (let i = 0; i < 3; i++) await tick(16);
    const seen = [["depart", read()]];
    let held = null, x = 0, y = 0;
    const touch = (type) => new TouchEvent(type, { bubbles: true, cancelable: true, touches: type === "touchend" ? [] : [new Touch({ identifier: 1, target: held.zone, clientX: x, clientY: y })] });
    const mouse = (type, extra) => new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, buttons: 1, ...extra });
    for (let i = 0; i < steps; i++) {
      let what = "image"; const dice = random();
      if (dice < 0.6) await tick(between(3, 40));
      else if (held) {
        if (dice < 0.94) {
          const sway = random() < 0.1 ? 60 : 8;
          x += whole(-30, 30) + held.way[0]; y += whole(-sway, sway) + held.way[1]; now += between(1, 20); what = `glisse ${x},${y}`;
          await send(held.touch ? held.zone : document, held.touch ? touch("touchmove") : mouse("mousemove"));
        } else {
          now += random() < 0.2 ? 200 : 5; what = "leve";
          await send(held.touch ? held.zone : document, held.touch ? touch("touchend") : mouse("mouseup", { buttons: 0 })); held = null;
        }
      } else if (dice < 0.78) {
        const all = zones(), zone = all[whole(0, all.length - 1)], box = zone.getBoundingClientRect(), tall = getComputedStyle(zone.firstElementChild).flexDirection === "column", way = whole(-25, 25);
        x = Math.round(box.x + box.width / 2); y = Math.round(box.y + box.height / 2); what = "appuie";
        held = { zone, touch: random() < 0.4, way: tall ? [0, way] : [way, 0] };
        await send(zone, held.touch ? touch("touchstart") : mouse("mousedown"));
      } else if (dice < 0.82) { what = "menu"; await send(zones()[0], mouse("contextmenu", { button: 2, buttons: 2 })); }
      else if (dice < 0.88) { const way = random() < 0.5 ? "ArrowLeft" : "ArrowRight"; what = way; await send(document.querySelector("[data-slot=carousel]"), new KeyboardEvent("keydown", { key: way, bubbles: true, cancelable: true })); }
      else {
        const all = [...document.querySelectorAll("button:not(:disabled), .cursor-pointer[data-slot=carousel-item]")];
        if (all.length) { const n = whole(0, all.length - 1); what = `clic ${n}`; await send(all[n], mouse("click", { buttons: 0 })); }
      }
      seen.push([what, read()]);
    }
    // Puis jusqu'a l'arret complet.
    if (held) await send(held.touch ? held.zone : document, held.touch ? touch("touchend") : mouse("mouseup", { buttons: 0 }));
    for (let i = 0; i < 160; i++) { await tick(16); if (i % 8 === 7) seen.push(["repos", read()]); }
    return seen;
  };
}

const server = await serve(), { run, load, errors, close } = await tab(motion);
let same = 0, images = 0, bad = 0;
for (const id of ids) {
  const misses = []; let total = 0; const places = new Set();
  for (let seed = 1; seed <= runs; seed++) {
    const sides = [];
    for (const side of ["react", "rust"]) { await load(`${server.origin}/${side}#${id}`); sides.push(await run(`new Promise((ok) => setTimeout(ok, 60)).then(() => bench(${seed * 7919}, ${steps}))`)); }
    const [a, b] = sides, at = a.findIndex(([what, line], i) => what !== b[i]?.[0] || line !== b[i]?.[1]);
    total += a.length; for (const [, line] of a) places.add(line);
    if (at >= 0) misses.push(`graine ${seed}, pas ${at} (${a[at][0]}, apres ${a.slice(Math.max(0, at - 4), at).map((s) => s[0]).join(", ")})\n    react ${a[at][1].slice(0, 200)}\n    rust  ${b[at]?.[1].slice(0, 200)}`);
  }
  images += total; if (misses.length) bad++; else same++;
  console.log(`${id} : ${runs - misses.length}/${runs} suites identiques, ${total} releves, ${places.size} positions differentes`);
  for (const miss of misses.slice(0, 2)) console.log(`  ${miss}`);
}
console.log(`${same}/${same + bad} exemples identiques, ${images} releves ; erreurs : ${[...new Set(errors)].join(" ; ").slice(0, 300) || "aucune"}`);
await close(); server.close();
process.exit(bad ? 1 : 0);
