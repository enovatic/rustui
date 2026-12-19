// Ecrit `file_upload_reference.in` : ce que `formatBytes` de l'original donne pour des tailles choisies et tirees au hasard (graine fixe).
//   node file-upload-reference.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";

const at = (path) => new URL(`../../${path}`, import.meta.url);
const source = readFileSync(at(".tools/upstream/reui/registry-reui/bases/base/hooks/use-file-upload.ts"), "utf8");
const code = stripTypeScriptTypes(source.slice(source.indexOf("export const formatBytes")).replace("export ", ""));
const formatBytes = new Function(`${code}; return formatBytes;`)();

let seed = 4711;
const random = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const sizes = [0, 1, 512, 697, 1023, 1024, 1025, 1152, 1536, 10240, 353126, 2048000];
for (let unit = 1; unit < 9; unit++) sizes.push(1024 ** unit, 1024 ** unit * 1.125, 1024 ** unit * 1023.999);
for (let i = 0; i < 200; i++) sizes.push(Math.floor(2 ** (random() * 60)));
for (let i = 0; i < 60; i++) sizes.push(8 * Math.floor(random() * 20000) + 1024);

const num = (n) => (Number.isInteger(n) && n < 1e21 ? `${BigInt(n)}.0` : String(n).replace("e+", "e"));
const cases = sizes.map((size, i) => [size, i % 4, formatBytes(size), formatBytes(size, i % 4)]);
const lines = cases.map(([size, digits, plain, custom]) => `    (${num(size)}, ${digits}, "${plain}", "${custom}"),`);
writeFileSync(at("crates/rustui/src/components/file_upload_reference.in"), `// Genere par tools/parity/file-upload-reference.mjs : ne pas modifier.\n[\n${lines.join("\n")}\n]\n`);
console.log(`${cases.length} tailles`);
