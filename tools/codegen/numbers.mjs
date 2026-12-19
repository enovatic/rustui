// Releve ce que Base UI lit, arrondit et ecrit, pour controler crates/rustui/src/number.rs.
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const ROOT = resolve(import.meta.dirname, "../..");
const load = (path) => import(pathToFileURL(join(ROOT, ".tools/oracle/node_modules/@base-ui/react/esm", path)));
const { parseNumber, getNumberLocaleDetails } = await load("number-field/utils/parse.js");
const { toValidatedNumber } = await load("number-field/utils/validate.js");
const { getFormatter } = await load("utils/formatNumber.js");

const FORMATS = [undefined, { style: "percent" }, { style: "percent", maximumFractionDigits: 1 }, { style: "currency", currency: "USD" }, { style: "currency", currency: "EUR" }, { style: "unit", unit: "percent" }, { style: "unit", unit: "kilometer-per-hour" }, { style: "unit", unit: "kilogram" }, { maximumFractionDigits: 2 }, { minimumFractionDigits: 2, maximumFractionDigits: 4 }, { useGrouping: false }];
const LOCALES = [undefined, "en-US", "fr-FR", "de-DE", "de-CH", "ar-EG", "zh-CN", "hi-IN", "pl-PL"];
const TEXTS = ["5", "1,234.5", "1.234,5", "1 234,5", "1 234,5", "1 234,56 €", "1'234.5", "1’234.5", "-12", "12-", "+7", "7+", "−3", "–4", "(5)", "$1,234.50", "€ 12", "12 €", "25%", "25 %", "٢٥٪", "5‰", "१२", "١٢٣", "٬١٢٣٫٥", "۱۲۳", "三", "一二", "〇五", "１２．５", "１，２３４", "1.2.3", "abc", "", " ", "-", "+", ".", "-.5", ".5", "5.", "1e3", "2E-2", "1e", "Infinity", "-infinity", "∞", "12abc", "12 km/h", "70 kg", "0x10", "00012", "‎-5", "1,2,3", "- 5", "5 -"];

const marks = {}, parse = [];
for (const options of FORMATS) for (const locale of LOCALES) {
  const key = JSON.stringify([options ?? null, locale ?? null]);
  const of = (l) => ({ ...getNumberLocaleDetails(l, options), units: getFormatter(l, options).formatToParts(1).filter((p) => p.type === "unit").map((p) => p.value) });
  marks[key] = Object.fromEntries((locale ? [locale] : ["", "ar", "zh"]).map((l) => [l, of(l || undefined)]));
  for (const text of TEXTS) parse.push({ key, options: options ?? {}, ...(locale && { locale }), text, value: parseNumber(text, locale, options) });
}
const validate = [], write = [];
const VALUES = [0, 1, -1, 2.5, 7.3, 0.1 + 0.2, 99.9999, -3.75, 1234.5678, 12.345, 0.0005, -0.0005, 1.0005, 250, 8.499];
for (const options of [undefined, { maximumFractionDigits: 0 }, { minimumFractionDigits: 2, maximumFractionDigits: 2 }, { maximumFractionDigits: 20 }])
  for (const value of VALUES) for (const [min, max] of [[], [0, 100], [1, 10], [-5, 5]]) for (const step of [undefined, 1, -1, 0.1, -0.1, 5, -5, 10])
    for (const small of step ? [false, true] : [false]) for (const snap of step ? [true, false] : [false]) for (const clamp of [true, false]) {
      const result = toValidatedNumber(value, { step, format: options, minWithDefault: min ?? Number.MIN_SAFE_INTEGER, maxWithDefault: max ?? Number.MAX_SAFE_INTEGER, minWithZeroDefault: min ?? 0, snapOnStep: snap, small, clamp });
      validate.push({ value, options: options ?? {}, min, max, step, small, snap, clamp, result: result === 0 ? 0 : result });
    }
for (const options of FORMATS) for (const value of [...VALUES, 1234567.891, -42000]) write.push({ options: options ?? {}, value, text: getFormatter("en-US", options).format(value) });
writeFileSync(join(ROOT, "crates/rustui/tests/fixtures/numbers.json"), JSON.stringify({ marks, parse, validate, write }));
console.log(parse.length, "lectures,", validate.length, "arrondis,", write.length, "ecritures");
