// Genere crates/rustui/src/phone/{data,flags}.rs depuis libphonenumber-js, react-phone-number-input et country-flag-icons (MIT).
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
const modules = new URL("../../.tools/oracle/node_modules/", import.meta.url);
const read = (path) => readFileSync(new URL(path, modules), "utf8");
const require = createRequire(new URL("../package.json", modules));
const { renderToStaticMarkup } = require("react-dom/server"), { createElement } = require("react"), flags = require("country-flag-icons/react/3x2");
const metadata = JSON.parse(read("libphonenumber-js/metadata.min.json")), names = JSON.parse(read("react-phone-number-input/locale/en.json"));

const text = (s) => (s.includes("\\") || s.includes('"') ? `r#"${s}"#` : `"${s}"`);
const option = (v, show) => (v ? `Some(${show(v)})` : "None");
const list = (v, show) => `&[${(v || []).map(show).join(", ")}]`;
const format = ([pattern, shape, leading, rule, optional, international]) =>
  `Format { pattern: ${text(pattern)}, shape: ${text(shape)}, leading_digits: ${list(leading, text)}, prefix_rule: ${option(rule, text)}, prefix_optional: ${!!optional}, international: ${option(international, text)} }`;
const kind = (type) => option(type, ([pattern, lengths]) => `Kind { pattern: ${text(pattern ?? "")}, lengths: ${option(lengths, (l) => list(l, String))} }`);
const plan = (code, m) => `Plan { country: ${text(code)}, name: ${text(names[code] ?? code)}, calling_code: ${text(m[0])}, idd_prefix: ${option(m[1], text)}, pattern: ${text(m[2])}, lengths: ${list(m[3], String)}, formats: ${option(m[4], (f) => list(f, format))}, national_prefix: ${option(m[5], text)}, prefix_rule: ${option(m[6], text)}, prefix_for_parsing: ${option(m[7], text)}, prefix_transform: ${option(m[8], text)}, prefix_optional: ${!!m[9]}, leading_digits: ${option(m[10], text)}, kinds: ${option(m[11], (k) => list(k, kind))} }`;

const countries = Object.entries(metadata.countries), shared = Object.entries(metadata.nonGeographic);
const sorted = countries.map(([code]) => code).sort((a, b) => names[a].localeCompare(names[b]));
const license = "(MIT, Nikolay Kuchumov et catamphetamine). Ne pas modifier.";
const out = (name, body) => writeFileSync(new URL(`../../crates/rustui/src/phone/${name}.rs`, import.meta.url), body);
out("data", `// @generated par tools/codegen/phone.mjs depuis libphonenumber-js 1.13.18 et react-phone-number-input 3.4.18 ${license}
use super::metadata::{Format, Kind, Plan};

/// Pays, dans l'ordre des métadonnées.
pub(super) static COUNTRIES: &[Plan] = &[
${countries.map(([code, m]) => `    ${plan(code, m)},`).join("\n")}
];

/// Indicatifs sans pays : numéros gratuits ou satellites internationaux.
pub(super) static SHARED: &[Plan] = &[
${shared.map(([, m]) => `    ${plan("", m)},`).join("\n")}
];

/// Pays de chaque indicatif, le principal d'abord.
pub(super) static CALLING_CODES: &[(&str, &[&str])] = &[
${Object.entries(metadata.country_calling_codes).map(([code, list_]) => `    (${text(code)}, ${list(list_, text)}),`).join("\n")}
];

/// Pays, dans l'ordre de leur nom anglais.
pub(super) static BY_NAME: &[&str] = ${list(sorted, text)};
`);
const drawn = countries.filter(([code]) => flags[code]).map(([code]) => {
  const [, box, inner] = renderToStaticMarkup(createElement(flags[code])).match(/viewBox="([^"]*)"[^>]*>(.*)<\/svg>$/s);
  return `    (${text(code)}, "${box}", r##"${inner}"##),`;
});
out("flags", `// @generated par tools/codegen/phone.mjs depuis country-flag-icons 1.6.20 ${license}

/// Code du pays, cadre et dessin de son drapeau.
pub(super) static FLAGS: &[(&str, &str, &str)] = &[
${drawn.join("\n")}
];
`);
console.log(`${countries.length} pays, ${shared.length} indicatifs partages, ${drawn.length} drapeaux`);
