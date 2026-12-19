// Ecrit les cas d'essai du moteur de graphiques a partir de Recharts et de d3 eux-memes : node chart-fixtures.mjs
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const MODULES = resolve(import.meta.dirname, "../../.tools/oracle/node_modules");
const require = createRequire(`${MODULES}/recharts/package.json`);
const lib = (path) => require(`${MODULES}/recharts/lib/${path}`);
const { getNiceTickValues, getTickValuesFixedDomain } = lib("util/scale/getNiceTickValues.js");
const { configBezier } = lib("animation/easing.js");
const { Rectangle } = lib("shape/Rectangle.js"), { Sector } = lib("shape/Sector.js");
const { createElement } = require("react"), { renderToStaticMarkup } = require("react-dom/server");
const shape = await import("d3-shape"), { ticks } = await import("d3-array");

// Suite fixe : les cas sont les memes a chaque execution.
let seed = 1;
const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647, pick = (list) => list[Math.floor(random() * list.length)];
const between = (a, b, digits = 2) => Number((a + random() * (b - a)).toFixed(digits));
const drawn = (component, props) => renderToStaticMarkup(createElement(component, props)).match(/ d="([^"]*)"/)?.[1] ?? null;
const times = (n, make) => Array.from({ length: n }, (_, i) => make(i));

const curves = times(60, () => {
  const type = pick(["linear", "natural", "monotoneX", "monotoneY", "step", "stepBefore", "stepAfter"]);
  let at = 0;
  const points = times(pick([1, 2, 3, 6, 9]), () => (random() < 0.12 ? null : [(at += between(5, 60)), between(0, 200, 4)]));
  const base = points.map((p) => [p?.[0] ?? 0, 204]), curve = shape[`curve${type[0].toUpperCase()}${type.slice(1)}`], defined = (p) => p != null;
  const index = points.map((p, i) => i);
  return { type, points, base, line: shape.line().curve(curve).defined(defined)(points) ?? "", area: shape.area().curve(curve).defined((i) => points[i] != null).x1((i) => points[i][0]).y1((i) => points[i][1]).x0((i) => base[i][0]).y0(204)(index) ?? "" };
});
const rectangles = times(60, () => {
  const at = [between(0, 400, 5), between(0, 200, 5), between(-60, 60, 3), between(-150, 150, 3)], radius = pick([0, 4, 12, [4, 4, 0, 0], [4, 4, 4, 4], [40, 0, 3, 1]]);
  return { at, radius, path: drawn(Rectangle, { x: at[0], y: at[1], width: at[2], height: at[3], radius }) };
});
const sectors = times(80, () => {
  const inner = pick([0, between(10, 60, 1)]), start = pick([0, 90, between(-360, 360, 3)]), at = [140, 140, inner, inner + between(5, 60, 1), start, start + pick([360, -360, between(-359, 359, 3), between(-12, 12, 3)]), pick([0, 2, 10, 30])];
  return { at, path: drawn(Sector, { cx: at[0], cy: at[1], innerRadius: at[2], outerRadius: at[3], startAngle: at[4], endAngle: at[5], cornerRadius: at[6] }) };
});
const ease = configBezier("ease"), eases = times(101, (i) => [i / 100, ease(i / 100)]);
const clean = (n) => Number(n.toPrecision(12));
const domains = times(150, () => {
  const k = 10 ** pick([-2, -1, 0, 1, 2, 3]), a = random() < 0.5 ? 0 : clean(between(-1000, 1000) * k), b = clean(between(1, 1000) * k), decimals = random() < 0.5;
  return [a, b, decimals, getNiceTickValues([a, b], 5, decimals), getTickValuesFixedDomain([a, b], 5, decimals), ticks(a, b, 5)];
});
writeFileSync(resolve(import.meta.dirname, "../../crates/rustui/src/chart/fixtures.json"), JSON.stringify({ curves, rectangles, sectors, ease: eases, ticks: domains }));
