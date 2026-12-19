// Releve ce que le selecteur d'emojis d'origine lit et trouve dans emojibase-data : node emoji-reference.mjs <fichier> <pas>
// `pas` ne garde qu'un emoji sur n : 1 pour une verification complete, plus pour le jeu versionne.
import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
const source = readFileSync(new URL("../../.tools/upstream/reui/registry-reui/bases/base/reui/emoji-picker.tsx", import.meta.url), "utf8").replaceAll("\r", "");
const between = (from, to) => source.slice(source.indexOf(from), source.indexOf(to, source.indexOf(from)));
const code = [
  between("const GROUPS:", "const ENGLISH_ONLY_SHORTCODES"), between("type RawSkin", "const dataCache"), between("const fold =", "/** The value a pick stores"), between("export function getEmojiValue", "/* ----"),
].join("\n");
const own = stripTypeScriptTypes(`${code}\nexport { normalizeEmojibaseData as read, searchEmojis as search };`.replace(/^export (?=function|type)/gm, ""), { mode: "transform" });
const { read, search } = await import(`data:text/javascript,${encodeURIComponent(own)}`);

const [, , file, step = "1"] = process.argv;
const load = (path) => JSON.parse(readFileSync(new URL(`../../.tools/oracle/node_modules/emojibase-data/${path}`, import.meta.url), "utf8"));
const QUERIES = {
  en: ["heart", "red heart", ":+1:", "thumbsup", "cat", "cat face", "a", "fl fr", "ok", "smile", "Tada", " fire ", "👍", "❤", "1", "zzqx", ":", "face with", "o", "keycap"],
  fr: ["cœur", "coeur", "é", "drapeau", "tête", "TETE", "chat", "main", "etoile", "fête", "pouce"],
  de: ["herz", "groß", "ß", "GRÜN", "grun", "katze", "flagge", "über", "mädchen"],
  ja: ["ねこ", "ネコ", "ハート", "は", "が", "か", "笑", "ー"],
  "zh-hant": ["心", "貓", "笑 臉"], ru: ["сердце", "Ёлка", "кот"], hi: ["दिल", "बिल्ली"],
};
const cases = Object.entries(QUERIES).map(([locale, queries]) => {
  const all = load(`${locale}/data.json`).filter((_, i) => i % Number(step) === 0), kept = new Set(all.map((e) => e.hexcode));
  const messages = { groups: load(`${locale}/messages.json`).groups };
  const codes = [load("en/shortcodes/github.json"), load(`${locale}/shortcodes/cldr.json`)].map((map) => Object.fromEntries(Object.entries(map).filter(([k]) => kept.has(k))));
  const data = read(all, { locale, messages, shortcodes: codes });
  const emojis = data.emojis.map((e) => [e.id, e.emoji, e.label, e.tags, e.shortcodes, e.category, e.version, e.skins ?? null, e.skinVersion ?? null]);
  return { locale, data: JSON.stringify(all), messages: JSON.stringify(messages), codes: codes.map((c) => JSON.stringify(c)), categories: data.categories, emojis, searches: queries.map((q) => [q, search(data.emojis, q).map((e) => e.id)]) };
});
writeFileSync(file, JSON.stringify(cases));
console.log(`${cases.length} langues, ${cases.reduce((n, c) => n + c.emojis.length, 0)} emojis, ${cases.reduce((n, c) => n + c.searches.length, 0)} recherches`);
