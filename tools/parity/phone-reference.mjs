// Releve ce que libphonenumber-js rend pour des numeros tapes chiffre par chiffre : node phone-reference.mjs <fichier> <pas>
// `pas` ne garde qu'un cas sur n : 1 pour une verification complete, plus pour le jeu versionne.
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
const modules = new URL("../../.tools/oracle/node_modules/", import.meta.url);
const { AsYouType, parsePhoneNumberFromString: parsePhoneNumber } = createRequire(new URL("../package.json", modules))("libphonenumber-js/min");
const metadata = JSON.parse(readFileSync(new URL("libphonenumber-js/metadata.min.json", modules), "utf8"));
const mobiles = JSON.parse(readFileSync(new URL("libphonenumber-js/examples.mobile.json", modules), "utf8"));
const [, , file, step = "1"] = process.argv;

let seed = 7;
const random = (n) => (seed = (seed * 48271) % 2147483647) % n;
const some = (length) => Array.from({ length }, () => random(10)).join("");
const texts = [];
for (const [country, plan] of Object.entries(metadata.countries)) {
  const other = random(2) ? "FR" : "US", numbers = [mobiles[country] ?? some(9), some(plan[3][0]), some(plan[3].at(-1)), `${plan[5] || ""}${mobiles[country] ?? some(8)}`];
  for (const number of numbers) {
    const typed = [[country, number], [country, `${plan[0]}${number}`], [undefined, `+${plan[0]}${number}`], [other, `+${plan[0]}${number}`], [other, `00${plan[0]}${number}`], [other, number]];
    for (const [from, whole] of typed) for (let end = 1; end <= whole.length + 1; end++) texts.push([from, end > whole.length ? `${whole}5` : whole.slice(0, end)]);
  }
}
for (const code of Object.keys(metadata.nonGeographic)) for (let end = 1; end < 13; end++) texts.push([undefined, `+${code}12345678901`.slice(0, end + 1)]);

const known = (phone) => phone && [phone.country ?? null, phone.number, phone.formatNational(), phone.formatInternational(), phone.isValid(), phone.isPossible()];
const cases = texts.filter((_, i) => i % Number(step) === 0).map(([country, text]) => {
  const typing = new AsYouType(country), shown = typing.input(text);
  return [country ?? null, text, shown, typing.getNumberValue() ?? null, typing.getCountry() ?? null, known(typing.getNumber()) ?? null, known(parsePhoneNumber(text, country)) ?? null];
});
writeFileSync(file, `[\n${cases.map((c) => JSON.stringify(c)).join(",\n")}\n]\n`);
console.log(`${cases.length} cas`);
