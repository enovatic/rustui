// Releve ce que le selecteur de couleurs d'origine lit et ecrit, pour controler crates/rustui/src/components/color_picker/color.rs.
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const ROOT = resolve(import.meta.dirname, "../..");
const { transformSync } = createRequire(join(ROOT, ".tools/oracle/package.json"))("esbuild");

// Seule la partie calcul du composant est executee : elle ne depend ni de React ni de la page.
const source = readFileSync(join(ROOT, ".tools/upstream/reui/registry-reui/bases/base/reui/color-picker.tsx"), "utf8").replaceAll("\r\n", "\n");
const math = source.slice(source.indexOf("type Triple ="), source.indexOf("export const DEFAULT_COLOR_PICKER_I18N"));
const { code } = transformSync(`${math}\nexport { nameColor, fixed }`, { loader: "ts", format: "esm" });
const { parseColor, formatColor, nameColor, getForegroundColor, isColorInSrgb, getContrastRatio, fixed } = await import(`data:text/javascript;base64,${Buffer.from(code).toString("base64")}`);

const texts = new Set(["", " ", "#", "#12", "#12345", "#1234567", "#xyz", "red", "Tomato", " REBECCAPURPLE ", "transparent", "currentColor", "var(--x)", "inherit", "abc", "fab", "#abcd", "12345678", "#FFFFFF80",
  "rgb(1 2 3)", "rgb(1,2,3)", "rgba(1, 2, 3, .5)", "rgb(1 2 3 / 50%)", "rgb(1 2 3 / 0.996)", "rgb(1 2 3 / )", "rgb(1 2 3 / 4 / 5)", "rgb(1 2)", "rgb(50% 50% 50%)", "rgb(none 300 -5)", "rgb(1. 2 .5)", "rgb(1e2 2e-1 +3)", "rgb(1 2 3deg)", "rgb(\n  10\n  20\n  30\n)", "rgb(1 2 3 4)", "rgb(1 2 3 4 5)", "rgba(1 2 3 4 / 5)", "rgb(inf 1 2)", "rgb(1e999 2 3)",
  "hsl(0.5turn 50% 50%)", "hsl(-30 100% 50%)", "hsl(200grad 40 60)", "hsl(3.14159rad 40% 60%)", "hsl(10% 40% 60%)", "hsla(120deg, 100%, 25%, 25%)", "hsl(200 0% 40%)", "hsb(210 60% 80%)", "hsv(359.99 99.99% 99.99%)", "hwb(90 20% 30%)", "hwb(90 70% 60%)", "hwb(0 0% 0%)",
  "oklch(62.3% 0.214 259.815)", "oklch(0.623 50% 259.815deg)", "oklch(1.2 0.1 20)", "oklch(-1 0.1 20)", "oklch(50% 0.4 150)", "oklch(50% 0.4 30)", "oklch(90% 0.3 330)", "oklch(70% 0.35 200)", "oklch(50% 0 120)", "oklch(50% -1 120)", "oklch(99.9% 0.4 100)", "oklch(50% 0.1 359.9999)", "oklab(0.5 0.1 -0.1)", "oklab(50% 100% -100%)",
  "lab(50 40 -20)", "lab(50% 100% -100%)", "lab(5 0 0)", "lch(60 80 120)", "lch(60 120% 0.5turn)", "lch(100 0 0)",
  "color(srgb 1 0.5 0)", "color(srgb 1.2 0.5 -0.1)", "color(srgb-linear 0.2 0.5 0.8)", "color(display-p3 1 0 0)", "color(display-p3 0 1 0 / 0.5)", "color(a98-rgb 0.2 0.9 0.3)", "color(prophoto-rgb 0.4 0.8 0.1)", "color(rec2020 0.9 0.1 0.5)", "color(xyz 0.3 0.4 0.5)", "color(xyz-d65 30% 40% 50%)", "color(xyz-d50 0.3 0.4 0.5)", "color(nope 1 1 1)", "color(srgb 1 1 1 1)", "color(srgb 1 1)"]);
// Un tirage reproductible couvre les conversions et le passage des couleurs OKLCH dans sRGB.
let seed = 20260101;
const random = () => ((seed = (seed * 48271) % 2147483647) / 2147483647);
const pick = (max, digits) => Number((random() * max).toFixed(digits));
for (let i = 0; i < 600; i++) {
  texts.add(`#${Math.floor(random() * 0x1000000).toString(16).padStart(6, "0")}`);
  texts.add(`hsl(${pick(360, 1)} ${pick(100, 1)}% ${pick(100, 1)}% / ${pick(1, 2)})`);
  texts.add(`hsb(${pick(360, 1)} ${pick(100, 1)}% ${pick(100, 1)}%)`);
  texts.add(`oklch(${pick(100, 2)}% ${pick(0.4, 4)} ${pick(360, 2)})`);
}
for (const entry of /const NAMED_COLORS =([\s\S]*?)\n\nlet/.exec(source)[1].matchAll(/([a-z]+?)[\da-f]{6}(?= |")/g)) texts.add(entry[1]);

const read = [...texts].map((text) => {
  const color = parseColor(text);
  return { text, out: color && [...["hex", "rgb", "hsl", "hsb", "oklch"].map((format) => formatColor(color, format)), nameColor(color), getForegroundColor(color), String(isColorInSrgb(color)), fixed(getContrastRatio(color, "#336699"), 6)] };
});
writeFileSync(join(ROOT, "crates/rustui/tests/fixtures/colors.json"), JSON.stringify({ read }));
console.log(read.length, "couleurs relevees,", read.filter((c) => !c.out).length, "refusees");
