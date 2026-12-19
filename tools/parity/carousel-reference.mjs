// Ecrit `measure_reference.in` : ce que le moteur d'Embla 8.6.0 calcule sur des carrousels tires au hasard (graine fixe).
//   node carousel-reference.mjs
// Le moteur est cree avec `active: false` : il mesure, puis ne touche plus a la page, qui est ici simulee.
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import EmblaCarousel from "../../.tools/oracle/node_modules/embla-carousel/esm/embla-carousel.esm.js";

let seed = 20260;
const random = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const pick = (list) => list[Math.floor(random() * list.length)];
const between = (a, b) => Math.round(a + random() * (b - a));

const num = (n) => (Number.isInteger(n) ? `${Object.is(n, -0) ? 0 : n}.0` : String(n));
const list = (items, write = num) => `&[${items.map(write).join(", ")}]`;
const ALIGN = { start: "Start", center: "Center", end: "End" }, CONTAIN = { false: "Off", trimSnaps: "TrimSnaps", keepSnaps: "KeepSnaps" };

const cases = [];
for (let i = 0; i < 240; i++) {
  const vertical = random() < 0.3, rtl = !vertical && random() < 0.3, view = between(120, 700);
  const count = pick([1, 2, 3, 4, 5, 6, 8, 10]), gap = pick([0, 0, 4, 16]), margin = pick([0, 0, 8]);
  const even = random() < 0.6, size = pick([view, Math.round(view / 2), Math.round(view / 3), Math.round(view * 0.7), 50]);
  const container = { offsetTop: 0, offsetLeft: vertical ? 0 : pick([0, -gap]), offsetWidth: view, offsetHeight: view };
  const edge = pick([0, gap]);
  let at = edge;
  const slides = Array.from({ length: count }, () => {
    const own = even ? size : between(40, view);
    const place = rtl ? container.offsetLeft + view - at - own : (vertical ? 0 : container.offsetLeft) + at;
    at += own + gap;
    return vertical ? { offsetTop: place, offsetLeft: 0, offsetWidth: view, offsetHeight: own } : { offsetTop: 0, offsetLeft: place, offsetWidth: own, offsetHeight: view };
  });
  const options = {
    active: false, axis: vertical ? "y" : "x", direction: rtl ? "rtl" : "ltr", align: pick(["start", "center", "end"]),
    containScroll: pick([false, "trimSnaps", "trimSnaps", "keepSnaps"]), slidesToScroll: pick([1, 1, 2, 3, "auto"]), loop: random() < 0.5,
  };
  const window = { getComputedStyle: () => ({ getPropertyValue: () => `${margin}px` }), matchMedia: () => ({ matches: false, addEventListener() {} }) };
  const root = { ownerDocument: { defaultView: window }, children: [{ ...container, children: slides, style: {} }] };
  const engine = EmblaCarousel(root, options).internalEngine();
  const from = engine.scrollSnaps[Math.floor(random() * engine.scrollSnaps.length)] + between(-40, 40);
  engine.target.set(from);
  const moves = Array.from({ length: 4 }, () => between(-1.5 * view, 1.5 * view)).map((distance) => {
    const snapped = random() < 0.7, to = engine.scrollTarget.byDistance(distance, snapped);
    return `(${num(distance)}, ${snapped}, ${to.index}, ${num(to.distance)})`;
  });
  const jumps = engine.scrollSnaps.map((_, index) => [index, pick([-1, 0, 1])]).map(([index, way]) => `(${index}, ${num(way)}, ${num(engine.scrollTarget.byIndex(index, way).distance)})`);
  const rect = (r) => `(${[r.offsetTop, r.offsetLeft, r.offsetWidth, r.offsetHeight].map(num).join(", ")})`;
  const group = options.slidesToScroll === "auto" ? "Auto" : `Count(${options.slidesToScroll})`;
  // Les points de boucle n'ont de sens qu'en boucle.
  const loops = engine.options.loop ? engine.slideLooper.loopPoints.map((p) => { engine.offsetLocation.set(p.loopPoint + 1); const before = p.target(); engine.offsetLocation.set(p.loopPoint); return `(${p.index}, ${num(p.loopPoint)}, ${num(before)}, ${num(p.target())})`; }) : [];
  cases.push(`Reference {
    vertical: ${vertical}, rtl: ${rtl}, align: CarouselAlign::${ALIGN[options.align]}, contain: CarouselContain::${CONTAIN[options.containScroll]}, group: CarouselGroup::${group}, looped: ${options.loop},
    container: ${rect(container)}, slides: &[${slides.map(rect).join(", ")}], end_margin: ${num(margin)},
    loops: ${engine.options.loop}, content: ${num(engine.slideLooper && -engine.limit.min + engine.limit.max)},
    snaps: ${list(engine.scrollSnaps)}, progress: ${list(engine.scrollSnapList)},
    registry: &[${engine.slideRegistry.map((g) => `&[${g.join(", ")}]`).join(", ")}],
    loop_points: &[${loops.join(", ")}],
    from: ${num(from)}, moves: &[${moves.join(", ")}], jumps: &[${jumps.join(", ")}],
}`);
}
const file = resolve(import.meta.dirname, "../../crates/rustui/src/components/carousel/measure_reference.in");
writeFileSync(file, `// Ecrit par tools/parity/carousel-reference.mjs.\n[\n${cases.join(",\n")}\n]\n`);
console.log(`${cases.length} cas`);
process.exit(0);
