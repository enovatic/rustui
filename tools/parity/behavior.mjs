// Joue les memes clics et touches sur l'exemple React d'origine et sur l'exemple Leptos compile en WebAssembly,
// puis compare DOM, focus et etat des champs apres chaque action.
//   node behavior.mjs [filtre-regex] [--details N]
// Prerequis : Chrome lance par .tools/rea-browser.ps1 ; behavior.sh compile les deux cotes.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, page_tools, press, serve, tab } from "./chrome.mjs";

const args = process.argv.slice(2);
const at = args.indexOf("--details");
const details = at >= 0 ? Number(args[at + 1]) : 10;
const filter = new RegExp(args[0] && !args[0].startsWith("--") ? args[0] : ".");
const html = JSON.parse(readFileSync(join(OUT, "leptos.json"), "utf8"));
const CONTROLS = "[role=checkbox],[role=switch],[role=radio],[role=tab],[aria-pressed],[data-slot=accordion-trigger],[data-slot=collapsible-trigger]";
const ids = Object.keys(html).filter((id) => filter.test(id) && /role="(checkbox|switch|radio|tab)"|aria-pressed|accordion-trigger|collapsible-trigger/.test(html[id]));

/** Fonctions executees dans la page. */
function bench(CONTROLS, tools) {
  const { settle, snapshot } = new Function(`return (${tools})()`)();
  const controls = () => [...document.querySelectorAll(CONTROLS)].filter((el) => el.checkVisibility());
  return {
    settle, snapshot,
    count: () => controls().length,
    point: (i) => { const el = controls()[i]; if (!el) return null; el.scrollIntoView({ block: "center" }); const r = el.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; },
    // Un seul arret par groupe : on part de son premier element atteignable.
    stops: () => controls().map((el, i) => [el, i]).filter(([el]) => el.tabIndex === 0).map(([, i]) => i),
    focus: (i) => controls()[i]?.focus(),
  };
}

async function play(t, side, id) {
  const { cdp, run, errors } = t;
  const url = `${server.origin}/${side}#${id}`;
  errors.length = 0;
  const steps = [];
  const record = async (name) => { await run("bench.settle()"); steps.push([name, await run("bench.snapshot()")]); };
  const load = () => t.load(url);
  await load();
  await record("montage");
  const count = Math.min(await run("bench.count()"), 6);
  for (let i = 0; i < count; i++) {
    const p = await run(`bench.point(${i})`);
    if (!p) continue;
    const mouse = { x: p[0], y: p[1], button: "left", clickCount: 1 };
    await cdp("Input.dispatchMouseEvent", { ...mouse, type: "mousePressed" });
    await cdp("Input.dispatchMouseEvent", { ...mouse, type: "mouseReleased" });
    await record(`clic ${i + 1}`);
  }
  await load();
  await run("bench.settle()");
  for (const stop of (await run("bench.stops()")).slice(0, 2)) {
    await run(`bench.focus(${stop})`);
    for (const key of ["ArrowRight", "ArrowDown", "End", " ", "ArrowLeft", "ArrowUp", "Home", "Enter", " "]) {
      await press(cdp, key);
      await record(`${stop + 1}:${key === " " ? "Espace" : key}`);
    }
  }
  return { steps, errors: [...new Set(errors)].map((e) => e.slice(0, 300)) };
}

// Un seul onglet : Chrome ralentit les animations des onglets en arriere-plan.
const server = await serve();
const chrome = await tab(bench, CONTROLS, String(page_tools));
const bad = {}, thrown = {}; let same = 0, total = 0;
for (const id of ids) {
  const react = await play(chrome, "react", id), rust = await play(chrome, "rust", id);
  if (rust.errors.length) thrown[id] = rust.errors;
  const out = [];
  if (react.steps.length !== rust.steps.length) out.push(["nombre d'etapes", `${react.steps.length} / ${rust.steps.length}`]);
  react.steps.forEach(([name, a], i) => {
    const b = rust.steps[i]?.[1] ?? [];
    total++;
    const missing = a.filter((l) => !b.includes(l)), extra = b.filter((l) => !a.includes(l));
    if (a.join("\n") !== b.join("\n")) out.push([name, ...(missing.length || extra.length ? [] : ["ordre different"]), ...missing.slice(0, 6).map((l) => `- ${l}`), ...extra.slice(0, 6).map((l) => `+ ${l}`)]);
    else same++;
  });
  if (out.length) bad[id] = out;
}
await chrome.close(); server.close();
writeFileSync(join(OUT, "behavior.json"), JSON.stringify({ tested: ids, bad, thrown }, null, 1));
console.log(`${ids.length - Object.keys(bad).length}/${ids.length} exemples interactifs au comportement identique (${same}/${total} etapes) ; ${Object.keys(thrown).length} avec erreurs console`);
for (const [id, steps] of Object.entries(bad).slice(0, details)) console.log(`\n${id}\n  ${steps[0].map((l) => l.replace(/(\/[^ /]+)+(\/[^ /]+\/[^ /]+)(?= )/, "…$2").slice(0, 230)).join("\n  ")}${steps.length > 1 ? `\n  … ${steps.length - 1} autre(s) etape(s)` : ""}`);
for (const [id, e] of Object.entries(thrown).slice(0, 5)) console.log("erreur", id, e[0]);
process.exitCode = Object.keys(bad).length ? 1 : 0;
