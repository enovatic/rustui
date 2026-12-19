// Captures des tableaux de bord pour le site : a executer dans Playwright, le site servi sur le port 4300.
// Puis `python tools/site/shots.py` les convertit en WebP dans crates/rustui-site/public/shots.
async (page) => {
  const context = await page.context().browser().newContext({ deviceScaleFactor: 2, viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  const tab = await context.newPage();
  const errors = [];
  tab.on("pageerror", (e) => errors.push(e.message));
  for (const lang of ["en", "fr"])
    for (const slug of ["sales", "project", "support", "operations", "treasury"])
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
