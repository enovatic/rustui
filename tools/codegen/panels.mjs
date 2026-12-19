// Releve les partages que calcule react-resizable-panels, pour controler crates/rustui/src/resize.rs.
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const ROOT = resolve(import.meta.dirname, "../..");
const map = JSON.parse(readFileSync(join(ROOT, ".tools/oracle/node_modules/react-resizable-panels/dist/react-resizable-panels.js.map"), "utf8"));
const dir = mkdtempSync(join(tmpdir(), "panels-"));
map.sources.forEach((source, i) => {
  const at = source.indexOf("lib/");
  if (at < 0) return;
  const file = join(dir, source.slice(at));
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, map.sourcesContent[i]);
});
registerHooks({ resolve: (name, ctx, next) => (name.startsWith(".") && !/\.\w+$/.test(name) ? next(`${name}.ts`, ctx) : next(name, ctx)) });
const load = async (name) => (await import(pathToFileURL(join(dir, `lib/${name}.ts`))))[name.split("/").pop()];
const adjust = await load("global/utils/adjustLayoutByDelta");
const validate = await load("global/utils/validateAxisLayout");
const starting = await load("global/utils/calculateDefaultLayout");
const aria = await load("global/utils/calculateSeparatorAriaValues");
const preserve = await load("global/utils/preserveFixedItemSizes");
const grow = await load("flex/utils/toFlexGrow");
const { getImperativeItemMethods } = await import(pathToFileURL(join(dir, "lib/global/utils/getImperativeItemMethods.ts")));
const axes = await import(pathToFileURL(join(dir, "lib/global/mutable-state/axes.ts")));

let seed = 7;
const random = () => ((seed = (seed * 48271) % 2147483647) / 2147483647);
const pick = (list) => list[Math.floor(random() * list.length)];
const size = (max) => Math.round(random() * max * 10) / 10;
const array = (layout, items) => items.map((x) => layout[x.itemId]);
const object = (list) => Object.fromEntries(list.map((x, i) => [`p${i}`, x]));
const tried = (fn) => { try { return fn(); } catch { return null; } };

const out = { shift: [], starting: [], announce: [], resize: [], rescale: [], grow: [] };
for (let n = 0; n < 1200; n++) {
  const count = 2 + Math.floor(random() * 3);
  const items = Array.from({ length: count }, (_, i) => {
    const collapsible = random() < 0.4, min = pick([0, 5, 10, 15, 20, 25]);
    return { itemId: `p${i}`, minSize: min, maxSize: pick([100, 100, 100, 80, 60, 45]), collapsible, collapsedSize: collapsible ? pick([0, 0, 4]) : 0, collapsedThreshold: collapsible && random() < 0.3 ? pick([1, 3, 6]) : undefined, defaultSize: random() < 0.6 ? size(70) : undefined, disabled: random() < 0.1 || undefined };
  });
  const limits = items.map((x) => ({ min: x.minSize, max: x.maxSize, default: x.defaultSize, collapsible: x.collapsible, collapsed: x.collapsedSize, threshold: x.collapsedThreshold, disabled: !!x.disabled }));
  const first = starting(items);
  out.starting.push({ limits, result: array(first, items) });
  const start = tried(() => validate({ layout: first, itemConstraints: items }));
  if (!start || Object.values(start).some((x) => !Number.isFinite(x))) continue;
  out.starting.at(-1).validated = array(start, items);
  const p = Math.floor(random() * (count - 1)), delta = pick([1, -1]) * pick([5, 100, size(10), size(40), size(100)]);
  const before = random() < 0.5 ? start : adjust({ delta: size(40) - 20, initialLayout: start, itemConstraints: items, pivotIndices: [p, p + 1], prevLayout: start, trigger: "mouse-or-touch" });
  for (const trigger of ["mouse-or-touch", "keyboard", "imperative-api"]) {
    const result = adjust({ delta, initialLayout: start, itemConstraints: items, pivotIndices: [p, p + 1], prevLayout: before, trigger });
    out.shift.push({ delta, start: array(start, items), limits, first: p, current: array(before, items), cause: trigger, result: array(result, items) });
  }
  const { valueMin, valueMax, valueNow } = aria({ layout: before, itemConstraints: items, itemId: `p${p}`, itemIndex: p });
  out.announce.push({ layout: array(before, items), limits, index: p, min: valueMin, max: valueMax, now: valueNow });

  const fixed = items.map(() => random() < 0.4), [from, to] = [200 + size(900), 200 + size(900)];
  const axis = { id: "g", items: items.map((x, i) => ({ id: x.itemId, constraintProps: { groupResizeBehavior: fixed[i] ? "preserve-pixel-size" : "preserve-relative-size", ...x }, element: {} })), mutableState: { layouts: {}, expandedItemSizes: {} }, separators: [], orientation: "horizontal" };
  out.rescale.push({ layout: array(before, items), fixed, from, to, result: array(preserve({ axis, prevLayout: before, prevAxisSize: from, nextAxisSize: to }), items) });

  // Un groupe de 1000 pixels, mesure par la strategie que la bibliotheque prevoit pour ses grilles.
  const index = Math.floor(random() * count), wanted = size(100);
  axis.layoutStrategy = { calculateAvailableSize: () => 1000 };
  axis.items.forEach((x, i) => { x.constraintProps = { ...items[i], groupResizeBehavior: undefined, minSize: items[i].minSize * 10, maxSize: items[i].maxSize * 10, defaultSize: undefined, collapsedSize: items[i].collapsedSize * 10, collapsedThreshold: items[i].collapsedThreshold === undefined ? undefined : items[i].collapsedThreshold * 10 }; });
  const state = { defaultLayoutDeferred: false, derivedItemConstraints: items.map((x) => ({ ...x, defaultSize: undefined, groupResizeBehavior: undefined, snapSizes: [] })), axisSize: 1000, layout: before, requestedAxisSize: 1000, requestedLayout: before, separatorToItems: new Map() };
  axes.updateMountedAxis(axis, state);
  const called = tried(() => { getImperativeItemMethods({ axisId: "g", itemId: `p${index}` }).resize(wanted * 10); return axes.getMountedAxisState("g").layout; });
  if (called) out.resize.push({ layout: array(before, items), limits, index, size: wanted, result: array(called, items) });
  axes.deleteMutableAxis(axis);
}
for (const x of [0, 5.882, 9.404, 13.725, 30, 33.333, 33.334, 50, 70, 90.596, 100]) out.grow.push([x, grow(x)]);
rmSync(dir, { recursive: true });
writeFileSync(join(ROOT, "crates/rustui/tests/fixtures/panels.json"), JSON.stringify(out));
console.log(Object.entries(out).map(([k, v]) => `${k} ${v.length}`).join(", "));
