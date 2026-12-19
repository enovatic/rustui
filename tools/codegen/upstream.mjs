// Execute un module TSX de ReUI hors de React, pour lire ses tables et appeler ses fonctions pures.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const ts = createRequire(join(ROOT, ".tools/oracle/package.json"))("typescript");

/** Valeurs exportees par `path`, plus les constantes privees `extra`. */
export function load(path, extra = []) {
  const text = readFileSync(join(ROOT, ".tools/upstream/reui", path), "utf8") + (extra.length ? `\nexport { ${extra.join(", ")} };` : "");
  const { outputText } = ts.transpileModule(text, { compilerOptions: { target: "ES2022", module: "CommonJS", jsx: "react" } });
  const module = { exports: {} };
  const stub = new Proxy(function () {}, { get: (_, k) => (k === "__esModule" ? false : stub), apply: () => stub });
  new Function("module", "exports", "require", "React", outputText)(module, module.exports, () => stub, stub);
  return module.exports;
}
