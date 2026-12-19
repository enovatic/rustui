// Tables de dates par langue, tirees de date-fns et des libelles de react-day-picker (MIT).
//   node locales.mjs   -> crates/rustui/src/date/locale.rs
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const ROOT = resolve(import.meta.dirname, "../..");
const require = createRequire(join(ROOT, ".tools/oracle/package.json"));
const { format } = await import(pathToFileURL(require.resolve("date-fns")));
const locales = await import(pathToFileURL(join(ROOT, ".tools/oracle/node_modules/react-day-picker/dist/esm/locale.js")));
const { DateLib } = await import(pathToFileURL(join(ROOT, ".tools/oracle/node_modules/react-day-picker/dist/esm/classes/DateLib.js")));

const LIST = [["EN_US", "enUS", "Anglais (États-Unis)"], ["FR", "fr", "Français"], ["DE", "de", "Allemand"], ["ES", "es", "Espagnol"], ["AR", "ar", "Arabe"], ["JA", "ja", "Japonais"], ["ZH_CN", "zhCN", "Chinois simplifié"]];
const str = (s) => JSON.stringify(s);
const list = (items) => `[${items.map(str).join(", ")}]`;

/** Date numerique telle que l'ecrit le navigateur, sous forme de motif. */
function numeric(code) {
  const parts = new Intl.DateTimeFormat(code, { calendar: "gregory", numberingSystem: "latn" }).formatToParts(new Date(2026, 1, 3));
  return parts.map(({ type, value }) => ({ day: "d".repeat(value.length), month: "M".repeat(value.length), year: "y" })[type] ?? value).join("");
}

const out = LIST.map(([name, key, title]) => {
  const locale = locales[key], options = { locale }, lib = new DateLib({ locale });
  const months = (p) => list(Array.from({ length: 12 }, (_, m) => format(new Date(2026, m, 1), p, options)));
  // Le 1er mars 2026 est un dimanche.
  const days = (p) => list(Array.from({ length: 7 }, (_, d) => format(new Date(2026, 2, 1 + d), p, options)));
  const long = (width) => str(locale.formatLong.date({ width }));
  const text = (label, ...args) => (typeof label === "function" ? label(...args) : label);
  const { labels } = locale;
  const day = new Date(2026, 1, 3), plain = labels.labelDayButton(day, {}, lib.options, lib);
  const around = (modifiers) => {
    const [before, after, ...rest] = labels.labelDayButton(day, modifiers, lib.options, lib).split(plain);
    if (after === undefined || rest.length) throw new Error(`${key} : libelle de jour inattendu`);
    return `(${str(before)}, ${str(after)})`;
  };
  // Intl ecrit l'annee d'abord dans ces langues ; les autres suivent date-fns.
  const caption = DateLib.yearFirstLocales.has(locale.code) ? "y'年'M'月'" : "LLLL y";
  if (format(day, caption, options) !== lib.formatMonthYear(day)) throw new Error(`${key} : mois et annee inattendus`);
  if (text(labels.labelGrid, day, lib.options, lib) !== lib.formatMonthYear(day)) throw new Error(`${key} : libelle de grille inattendu`);
  return `/// ${title}.
pub static ${name}: DateLocale = DateLocale {
    code: ${str(locale.code)},
    months: ${months("MMMM")},
    months_short: ${months("MMM")},
    months_alone: ${months("LLLL")},
    months_short_alone: ${months("LLL")},
    weekdays: ${days("EEEE")},
    weekdays_short: ${days("EEE")},
    weekdays_min: ${days("EEEEEE")},
    weekdays_narrow: ${days("EEEEE")},
    ordinals: ${list(Array.from({ length: 31 }, (_, d) => format(new Date(2026, 0, d + 1), "do", options)))},
    formats: [${["short", "medium", "long", "full"].map(long).join(", ")}],
    numeric: ${str(numeric(locale.code))},
    month_year: ${str(caption)},
    year_first: ${DateLib.yearFirstLocales.has(locale.code)},
    week_starts_on: ${locale.options?.weekStartsOn ?? 0},
    first_week_contains: ${locale.options?.firstWeekContainsDate ?? 1},
    labels: DateLabels {
        navigation: ${str(text(labels.labelNav))},
        previous_month: ${str(text(labels.labelPrevious))},
        next_month: ${str(text(labels.labelNext))},
        choose_month: ${str(text(labels.labelMonthDropdown))},
        choose_year: ${str(text(labels.labelYearDropdown))},
        week: ${str(text(labels.labelWeekNumber, "{}", {}))},
        week_header: ${str(text(labels.labelWeekNumberHeader))},
        today: ${around({ today: true })},
        selected: ${around({ selected: true })},
    },
};`;
});

writeFileSync(join(ROOT, "crates/rustui/src/date/locale.rs"), `//! Textes des dates par langue, d'après date-fns et react-day-picker (MIT).
//! Fichier généré par \`tools/codegen/locales.mjs\` : ne pas modifier à la main.

use super::{DateLabels, DateLocale};

${out.join("\n\n")}
`);
console.log(`${out.length} langues`);
