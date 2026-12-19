// Assemble crates/rustui/styles depuis ReUI et shadcn/ui, sans dependance npm ni regles propres au site.
//   style-<nom>.css : un style visuel ; base.css : jetons, variantes et socle ; reui.css : les 8 styles + le socle.
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const ROOT = resolve(import.meta.dirname, "../..");
const UP = join(ROOT, ".tools/upstream/reui"), NM = join(ROOT, ".tools/oracle/node_modules");
const OUT = join(ROOT, "crates/rustui/styles");
const HEADER = "/* Assemble par tools/codegen/styles.mjs depuis ReUI et shadcn/ui (MIT). Ne pas modifier. */\n";

mkdirSync(join(OUT, "vendor"), { recursive: true });
copyFileSync(join(NM, "tw-animate-css/dist/tw-animate.css"), join(OUT, "vendor/tw-animate.css"));
copyFileSync(join(NM, "shadcn/dist/tailwind.css"), join(OUT, "vendor/shadcn.css"));
copyFileSync(join(NM, "sonner/dist/styles.css"), join(OUT, "vendor/sonner.css"));
const styles = readdirSync(join(UP, "registry/styles")).filter((f) => /^style-\w+\.css$/.test(f));
for (const f of styles) copyFileSync(join(UP, "registry/styles", f), join(OUT, f));

let css = readFileSync(join(UP, "styles/globals.css"), "utf8").replaceAll("\r\n", "\n");
const edit = (from, to) => {
  if (!css.includes(from)) throw new Error(`globals.css a change, introuvable : ${from}`);
  css = css.replace(from, to);
};
edit('@import "tailwindcss";\n', ""); // importe par le projet, pour etre resolu depuis le projet
edit('@import "./default.css";\n', ""); // jetons reserves au site reui.io
edit('@import "tw-animate-css";', '@import "./vendor/tw-animate.css";');
edit('@import "shadcn/tailwind.css";', '@import "./vendor/shadcn.css";\n@import "./vendor/sonner.css";');
css = css.replace(/@import "\.\.\/registry\/styles\/style-\w+\.css" layer\(base\);\n/g, "");
// Les tables de fusion et les icones contiennent des noms de classes qui ne sont pas des usages.
edit("@custom-variant style-vega", '@source "../src";\n@source not "../src/tw_tables.rs";\n@source not "../src/icons/lucide.rs";\n\n@custom-variant style-vega');
// Sur reui.io, --font-inter vient de next/font. Sans repli, le texte passerait en police a empattements.
css = css.replaceAll("var(--font-inter)", 'var(--font-inter, "Inter", ui-sans-serif, system-ui, sans-serif)');
// Ce dernier bloc ne concerne que les pages de documentation du site.
css = css.slice(0, css.indexOf("@layer components {"));

writeFileSync(join(OUT, "base.css"), HEADER + css.trimEnd() + "\n"
  // Select et ScrollArea dessinent leurs propres barres : regle posee par Base UI (MIT), hors couche comme l'originale.
  + "\n.base-ui-disable-scrollbar {\n  scrollbar-width: none;\n}\n.base-ui-disable-scrollbar::-webkit-scrollbar {\n  display: none;\n}\n");
writeFileSync(join(OUT, "rustui.css"), HEADER + styles.map((f) => `@import "./${f}" layer(base);\n`).join("") + '@import "./base.css";\n');
console.log(styles.length, "styles,", css.length, "octets de socle");
