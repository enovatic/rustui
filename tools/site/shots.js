// Captures des tableaux de bord pour le site : a executer dans Playwright, le site servi sur le port 4300.
// Puis `python tools/site/shots.py` les convertit en WebP dans crates/rustui-site/public/shots.
async (page) => {
  const context = await page.context().browser().newContext({ deviceScaleFactor: 2, viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  const tab = await context.newPage();
  // Le planning du cabinet suit l'heure : les captures le montrent toujours un mercredi à 10 h 40.
  await tab.addInitScript(() => {
    if (!location.pathname.includes("/clinic/")) return;
    const Real = Date, shift = new Real(2026, 11, 16, 10, 40) - Real.now(), now = () => Real.now() + shift;
    window.Date = new Proxy(Real, {
      construct: (target, args) => (args.length ? new target(...args) : new target(now())),
      get: (target, key) => (key === "now" ? now : Reflect.get(target, key)),
    });
  });
  const errors = [];
  tab.on("pageerror", (e) => errors.push(e.message));
  for (const lang of ["en", "fr"])
    for (const slug of ["sales", "clinic", "project", "support", "operations", "treasury"])
      for (const theme of ["light", "dark"])
        for (const [form, width, height] of [["desktop", 1440, 900], ["phone", 390, 680]]) {
          await tab.setViewportSize({ width, height });
          await tab.goto(`http://localhost:4300/preview/${lang}/${slug}/?style=nova&theme=${theme}`);
          await tab.waitForSelector("html[data-ready]");
          await tab.waitForTimeout(1800);
          await tab.screenshot({ path: `target/shots/${lang}-${slug}-${form}-${theme}.png` });
        }
  await context.close();
  return errors;
}
