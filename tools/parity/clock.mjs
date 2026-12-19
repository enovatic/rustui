// Meme heure pour les deux cotes et pour tous les postes : les calendriers montrent la date du jour.
/** Jour que les deux cotes prennent pour aujourd'hui. `render-examples.rs` utilise la meme date. */
const START = "2026-12-17T10:00:00";

/** Remplace l'horloge de la page. Un mandataire garde le prototype de `Date` : @date-fns/tz en copie les methodes, et une sous-classe, qui n'en a aucune en propre, casserait ses fuseaux. */
const clock = (now) => `((Real, now) => {
  const Fake = new Proxy(Real, {
    construct: (target, args, self) => Reflect.construct(target, args.length ? args : [now()], self),
    get: (target, key) => (key === "now" ? now : Reflect.get(target, key)),
  });
  Real.prototype.constructor = Fake;
  globalThis.Date = Fake;
})(Date, ${now})`;

/** Horloge arretee, pour un rendu sans navigateur : le trait du present ne bouge pas d'une milliseconde. */
export const FROZEN_CLOCK = clock(`() => ${new Date(START).getTime()}`);

/** A executer avant tout autre script. L'horloge avance normalement, a partir de START. */
export const CLOCK = clock(`((now, shift) => () => now() + shift)(Date.now.bind(Date), ${new Date(START).getTime()} - Date.now())`);

/** Horloge d'une page deja ouverte, arretee a cette heure. */
export const stopClock = (time) => clock(`() => ${new Date(time).getTime()}`);
