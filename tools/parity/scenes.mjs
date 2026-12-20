// Scenes jouees par gesture.mjs : `on` choisit les exemples, `play` enchaine gestes et releves.
const slot = (name) => `[data-slot=${name}]`;
const has = (name) => (_, html) => html.includes(`data-slot="${name}"`);
const FAR = [1270, 890];

// ------------------------------------------------------------------ notifications
const TOAST = "[data-sonner-toast]";
const sonner = (id) => /^c-sonner-/.test(id) && !/^c-sonner-(7|10|21)$/.test(id);

const toastButtons = {
  name: "toast-affichage", toasts: true, on: sonner,
  async play(g) {
    const n = await g.count(slot("button"));
    for (let i = 0; i < n; i++) {
      await g.open();
      await g.click(await g.at(slot("button"), i));
      await g.wait(60);
      await g.record(`bouton ${i + 1}`);
      await g.move(await g.at(TOAST));
      await g.record(`bouton ${i + 1} survol`);
      const inside = await g.count(`${TOAST} button`);
      for (let j = 0; j < inside; j++) {
        if (j) { await g.open(); await g.click(await g.at(slot("button"), i)); await g.wait(60); await g.record(`bouton ${i + 1} encore`, { shot: false }); }
        await g.click(await g.at(`${TOAST} button`, j));
        await g.wait(500);
        await g.record(`bouton ${i + 1}, bouton interne ${j + 1}`);
      }
    }
  },
};
const toastStack = {
  name: "toast-pile", toasts: true, on: (id) => /^c-sonner-(1|2|4|18)$/.test(id),
  async play(g) {
    const n = await g.count(slot("button"));
    for (let i = 0; i < 5; i++) { await g.click(await g.at(slot("button"), i % n)); await g.wait(80); await g.record(`envoi ${i + 1}`); }
    await g.move(await g.at(TOAST));
    await g.record("survol : pile etalee");
    await g.wait(1000);
    await g.record("toujours etalee", { shot: false });
    await g.down(); await g.slide([0, -70], 6, 30);
    await g.record("glisse vers le haut, en cours");
    await g.up(); await g.wait(500);
    await g.record("jetee");
    await g.move(await g.at(TOAST)); await g.down(); await g.slide([0, -12], 4, 120); await g.up(); await g.wait(300);
    await g.record("glissement trop court");
    await g.move(FAR);
    await g.record("pointeur parti : pile repliee");
  },
};
const toastSwipe = {
  name: "toast-glisser", toasts: true, on: (id) => id === "c-sonner-3",
  async play(g) {
    for (let i = 0; i < 6; i++) for (const [dx, dy] of [[120, 0], [-120, 0], [0, 70], [0, -70]]) {
      await g.open();
      await g.click(await g.at(slot("button"), i)); await g.wait(60); await g.record(`place ${i + 1}`, { shot: false });
      await g.down(await g.at(TOAST)); await g.slide([dx, dy], 6, 20);
      await g.record(`place ${i + 1} vers ${dx},${dy}`);
      await g.up(); await g.wait(400);
      await g.record(`place ${i + 1} vers ${dx},${dy}, lachee`);
    }
  },
};
const toastKeys = {
  name: "toast-clavier", toasts: true, on: (id) => /^c-sonner-(6|8|18)$/.test(id),
  async play(g) {
    await g.focus(slot("button")); await g.key("Enter"); await g.wait(60); await g.record("envoi au clavier");
    for (let i = 0; i < 5; i++) { await g.key("Tab"); await g.record(`Tab ${i + 1}`); }
    await g.key("Escape"); await g.record("Echap");
    await g.open(); await g.focus(slot("button")); await g.key("Enter"); await g.wait(60);
    await g.focus(`${TOAST} button`); await g.record("bouton interne vise"); await g.key("Enter"); await g.wait(500); await g.record("bouton interne active");
  },
};
const toastLife = {
  name: "toast-duree", toasts: true, on: (id) => /^c-sonner-(1|5|7|21)$/.test(id),
  async play(g) {
    const shown = async (limit) => { const from = Date.now(); while (Date.now() - from < limit) { if (!(await g.count(TOAST))) return Math.round((Date.now() - from) / 250) * 250; await g.wait(40); } return "reste"; };
    await g.click(await g.at(slot("button"))); await g.wait(60);
    if (/-(7|21)$/.test(g.id)) for (const at of [0, 1, 2, 3]) { await g.record(`instant ${at}`); await g.wait(g.id.endsWith("7") ? 700 : 850); }
    g.note("disparition (quart de seconde)", await shown(9000));
    await g.record("fin");
    // Le survol suspend le compte a rebours.
    await g.open(); await g.click(await g.at(slot("button"))); await g.wait(400); await g.move(await g.at(TOAST));
    g.note("survolee", await shown(6000));
  },
};

// ------------------------------------------------------------------ curseurs
const THUMB = slot("slider-thumb"), CONTROL = slot("slider");
const upright = async (g, i) => (await g.read(CONTROL, i, "data-orientation")) === "vertical";
const sliderPointer = {
  name: "curseur-souris", on: has("slider"),
  async play(g) {
    const n = Math.min(await g.count(CONTROL), 2);
    for (let i = 0; i < n; i++) {
      const tall = await upright(g, i), along = (d) => (tall ? [0, -d] : [d, 0]);
      const spot = (f) => g.at(CONTROL, i, tall ? 0.5 : f, tall ? 1 - f : 0.5);
      await g.reveal(CONTROL, i);
      for (const f of [0.2, 0.85, 0.5]) { await g.click(await spot(f)); await g.record(`${i + 1} piste a ${f}`); }
      await g.down(await spot(0.5)); await g.slide(along(40)); await g.record(`${i + 1} glisse, en cours`);
      await g.slide(along(900), 10); await g.record(`${i + 1} glisse au dela du bord`);
      await g.slide(along(-1500), 10); await g.record(`${i + 1} glisse vers le debut`);
      await g.up(); await g.record(`${i + 1} lache`);
      await g.move(FAR); await g.record(`${i + 1} pointeur parti`);
    }
    await g.open();
    if (await upright(g, 0)) return;
    await g.touch(await g.at(CONTROL, 0, 0.3)); await g.slide([50, 2]); await g.record("doigt, en cours"); await g.lift(); await g.record("doigt leve");
  },
};
const sliderKeys = {
  name: "curseur-clavier", on: has("slider"),
  async play(g) {
    const n = Math.min(await g.count(THUMB), 3);
    for (let i = 0; i < n; i++) {
      await g.focus(`${THUMB} input`, i);
      for (const k of ["ArrowRight", "ArrowUp", "ArrowLeft", "ArrowDown", "Shift+ArrowRight", "Shift+ArrowLeft", "PageUp", "PageDown", "End", "ArrowRight", "Home", "ArrowLeft"]) { await g.key(k); await g.record(`${i + 1} ${k}`, { shot: k === "End" }); }
    }
    await g.key("Tab"); await g.record("Tab");
  },
};

// ------------------------------------------------------------------ zones qui defilent
const BAR = slot("scroll-area-scrollbar"), VIEW = slot("scroll-area-viewport");
const scrolling = {
  name: "defilement", on: has("scroll-area"),
  async play(g) {
    const n = Math.min(await g.count(VIEW), 2);
    for (let i = 0; i < n; i++) {
      await g.wait(300);
      const middle = await g.at(VIEW, i);
      await g.move(middle); await g.record(`${i + 1} survol`);
      await g.wheel(middle, 0, 90); await g.wait(200); await g.record(`${i + 1} molette`, { shot: false });
      await g.wait(1300); await g.record(`${i + 1} molette, apres`);
      await g.wheel(middle, 120, 0); await g.wait(1500); await g.record(`${i + 1} molette de cote`);
      await g.wheel(middle, 0, 5000); await g.wait(1500); await g.record(`${i + 1} fin`);
      await g.move(FAR); await g.record(`${i + 1} sortie`);
    }
    await g.open();
    const bars = Math.min(await g.count(slot("scroll-area-thumb")), 3);
    for (let i = 0; i < bars; i++) {
      const across = (await g.read(BAR, i, "data-orientation")) === "horizontal";
      const thumb = await g.at(slot("scroll-area-thumb"), i);
      await g.down(thumb); await g.slide(across ? [40, 0] : [0, 40]); await g.record(`barre ${i + 1} tiree`);
      await g.up(); await g.record(`barre ${i + 1} lachee`);
      await g.click(await g.at(BAR, i, across ? 0.95 : 0.5, across ? 0.5 : 0.95)); await g.wait(1200); await g.record(`barre ${i + 1}, clic sur la piste`);
    }
    await g.key("Tab"); await g.record("Tab");
  },
};

// ------------------------------------------------------------------ nombres
const NUMBER = slot("number-field-input");
const numbers = {
  name: "nombre", on: has("number-field"),
  async play(g) {
    const plus = slot("number-field-increment"), minus = slot("number-field-decrement");
    if (await g.count(plus)) {
      for (let i = 0; i < 3; i++) { await g.click(await g.at(plus)); await g.record(`plus ${i + 1}`); }
      for (let i = 0; i < 2; i++) { await g.click(await g.at(minus)); await g.record(`moins ${i + 1}`); }
      // Appui maintenu jusqu'a la borne : le nombre de repetitions ne depend alors plus de la machine.
      await g.down(await g.at(minus)); await g.wait(7500); await g.record("moins maintenu"); await g.up(); await g.record("moins relache");
      await g.move(FAR); await g.record("pointeur parti");
    }
    await g.open();
    await g.click(await g.at(NUMBER)); await g.record("clic dans le champ");
    for (const k of ["ArrowUp", "ArrowUp", "ArrowDown", "Shift+ArrowUp", "Shift+ArrowDown", "Home", "End", "PageUp"]) { await g.key(k); await g.record(k, { shot: false }); }
    const clear = async () => { for (let i = 0; i < 14; i++) await g.key("Backspace"); };
    await g.key("End"); await clear(); await g.record("efface");
    await g.key("Tab"); await g.record("vide, Tab");
    await g.focus(NUMBER); await g.key("End"); await clear();
    for (const k of ["1", "2", "a", "3"]) { await g.key(k); await g.record(`frappe ${k}`, { shot: false }); }
    await g.key("Tab"); await g.record("frappe, Tab");
    await g.focus(NUMBER); await g.key("End"); await clear(); await g.paste("7.456"); await g.record("collage"); await g.key("Enter"); await g.record("Entree"); await g.key("Tab"); await g.record("collage, Tab");
    await g.focus(NUMBER); await g.wheel(await g.at(NUMBER), 0, -100); await g.wait(200); await g.record("molette");
  },
};
const scrub = {
  name: "nombre-glisser", on: has("number-field-scrub-area"),
  async play(g) {
    const area = slot("number-field-scrub-area");
    await g.move(await g.at(area)); await g.record("survol");
    await g.down(); await g.slide([20, 0], 10); await g.wait(100); await g.record("glisse a droite", { shot: false });
    await g.slide([-30, 0], 10); await g.record("glisse a gauche", { shot: false });
    await g.up(); await g.wait(100); await g.record("lache");
  },
};

// ------------------------------------------------------------------ panneaux
const HANDLE = slot("resizable-handle");
const panels = {
  name: "panneaux", on: has("resizable-panel-group"),
  async play(g) {
    const n = await g.count(HANDLE);
    for (let i = 0; i < n; i++) {
      await g.open();
      const upright = (await g.read(HANDLE, i, "aria-orientation")) === "vertical", along = (d) => (upright ? [d, 0] : [0, d]);
      const p = await g.at(HANDLE, i);
      await g.move(p); await g.wait(300); await g.record(`${i + 1} survol`);
      await g.down(); await g.slide(along(37)); await g.record(`${i + 1} glisse`);
      await g.slide(along(-90)); await g.record(`${i + 1} glisse a l'envers`);
      await g.slide(along(600), 8); await g.record(`${i + 1} au dela du maximum`);
      await g.slide(along(-1200), 12); await g.record(`${i + 1} au dela du minimum`);
      await g.up(); await g.record(`${i + 1} lache`); await g.move(FAR); await g.record(`${i + 1} pointeur parti`);
      await g.double(await g.at(HANDLE, i)); await g.wait(100); await g.record(`${i + 1} double clic`);
      await g.focus(HANDLE, i);
      for (const k of ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp", "End", "Home", "Enter", "Enter", "F6"]) { await g.key(k); await g.record(`${i + 1} ${k}`, { shot: k === "Home" }); }
      await g.touch(await g.at(HANDLE, i)); await g.slide(along(45)); await g.record(`${i + 1} doigt`); await g.lift(); await g.record(`${i + 1} doigt leve`);
    }
  },
};

// ------------------------------------------------------------------ code a usage unique
const OTP = "[data-input-otp]";
const codes = {
  name: "code", on: has("input-otp"),
  async play(g) {
    const boxes = await g.count(slot("input-otp-slot"));
    await g.click(await g.at(slot("input-otp-slot"), 1)); await g.record("clic");
    if (await g.read(OTP, 0, "disabled") !== null) return;
    for (const k of ["1", "a", "2", "3", "ArrowLeft", "ArrowLeft", "9", "Shift+ArrowRight", "8", "Backspace", "Delete", "End", "4", "5", "6", "7", "8"]) { await g.key(k); await g.record(k, { shot: /\d/.test(k) }); }
    await g.click(await g.at(slot("input-otp-slot"), Math.min(2, boxes - 1))); await g.record("clic sur une case remplie");
    await g.key("Tab"); await g.record("Tab");
    await g.open(); await g.focus(OTP); await g.paste("123456"); await g.wait(60); await g.record("collage");
    await g.open(); await g.focus(OTP); await g.paste("12-ab 34"); await g.wait(60); await g.record("collage avec separateurs");
  },
};

// ------------------------------------------------------------------ note, etapes, sommaire, trace
const ratings = {
  name: "note", on: has("rating"),
  async play(g) {
    const stars = "[data-slot=rating-star-empty]", n = await g.count(stars);
    for (const i of [2, 4, 0].filter((i) => i < n)) {
      await g.move(await g.at(stars, i)); await g.record(`survol ${i + 1}`);
      await g.click(await g.at(stars, i)); await g.record(`clic ${i + 1}`);
    }
    await g.move(FAR); await g.record("pointeur parti");
    await g.key("Tab"); await g.record("Tab"); await g.key("Enter"); await g.record("Entree");
  },
};
const steps = {
  name: "etapes", on: has("stepper"),
  async play(g) {
    const buttons = `${slot("stepper")} button`, n = Math.min(await g.count(buttons), 6);
    for (let i = 0; i < n; i++) { if (i >= await g.count(buttons)) break; await g.click(await g.at(buttons, i)); await g.record(`clic ${i + 1}`); }
    // Les deux derniers boutons sont le plus souvent « precedent » et « suivant ».
    for (const [name, back] of [["suivant", 1], ["precedent", 2]]) for (let i = 1; i <= 5; i++) {
      const last = (await g.count(buttons)) - back;
      if (last < n) break;
      await g.click(await g.at(buttons, last)); await g.record(`${name} ${i}`);
    }
    for (const k of ["Tab", "ArrowRight", "ArrowDown", "Enter", "End", " ", "Home", "ArrowLeft", "Enter"]) { await g.key(k); await g.record(k === " " ? "Espace" : k, { shot: false }); }
  },
};
const spy = {
  name: "sommaire", on: has("scrollspy"),
  async play(g) {
    await g.wait(200); await g.record("depart");
    const links = "[data-scrollspy-anchor]", n = await g.count(links);
    for (let i = n - 1; i >= 0; i--) { await g.click(await g.at(links, i)); await g.wait(900); await g.record(`lien ${i + 1}`); }
    const view = (await g.count(VIEW)) ? VIEW : "#scrollspy-viewport, .overflow-y-auto";
    for (const d of [60, 180, 260, 2000, -300]) { await g.wheel(await g.at(view), 0, d); await g.wait(1500); await g.record(`molette ${d}`); }
  },
};
// Les traces avancent toutes seules : on mesure l'arrivee, jamais le milieu d'un compte a rebours.
const SETTLED = 7500;
const traces = {
  name: "trace", on: (id) => /^c-trace-/.test(id),
  async play(g) {
    await g.wait(SETTLED); await g.record("depart");
    const n = Math.min(await g.count("button"), 10);
    for (let i = 0; i < n; i++) {
      if (i >= await g.count("button")) break;
      await g.reveal("button", i); await g.click(await g.at("button", i)); await g.wait(150); await g.record(`clic ${i + 1}`);
    }
    await g.wait(SETTLED); await g.record("arrivee");
  },
};

// Exemples dont la logique est ecrite a la main : tous leurs boutons, puis leurs champs.
const OWN = /^c-(attachment-[235]|avatar-30|bubble-6|button-44|button-group-28|checkbox-16|collapsible-(7|9|10)|file-type-(8|12)|input-2[239]|input-group-3[79]|message-[47]|number-field-6|progress-8|rating-7|textarea-6)$/;
const own = {
  name: "main", on: (id) => OWN.test(id), toasts: true,
  async play(g) {
    const slow = { "c-message-7": 4500, "c-button-44": 3500, "c-avatar-30": 2000 }[g.id] ?? 1200;
    // L'etat de c-avatar-30 bascule toutes les deux secondes : on releve au milieu de chaque periode.
    await g.wait(g.id === "c-avatar-30" ? 1000 : slow); await g.record("depart");
    const controls = "button, [role=checkbox], [role=listitem] a", n = Math.min(await g.count(controls), 10);
    for (let i = 0; i < n; i++) {
      if (i >= await g.count(controls)) break;
      await g.reveal(controls, i); await g.click(await g.at(controls, i)); await g.wait(300); await g.record(`clic ${i + 1}`);
    }
    await g.wait(slow); await g.record("arrivee");
    await g.open(); await g.wait(slow);
    const fields = "input:not([type=range]), textarea", m = Math.min(await g.count(fields), 2);
    for (let i = 0; i < m; i++) {
      await g.click(await g.at(fields, i)); await g.record(`champ ${i + 1}`);
      for (const k of ["4", "a", "B"]) { await g.key(k); await g.record(`champ ${i + 1}, ${k}`, { shot: false }); }
      await g.paste("cdef1!"); await g.wait(60); await g.record(`champ ${i + 1}, collage`);
      await g.paste("x".repeat(290)); await g.wait(60); await g.record(`champ ${i + 1}, long collage`);
      await g.key("Enter"); await g.wait(150); await g.record(`champ ${i + 1}, Entree`);
      await g.key("Tab"); await g.record(`champ ${i + 1}, Tab`);
    }
  },
};

// ------------------------------------------------------------------ calendriers
const DAY = "[data-slot=calendar] td button";
const showCalendar = async (g) => { await g.open(); if (!(await g.count(DAY))) { await g.click(await g.at(slot("popover-trigger"))); await g.wait(300); } };
const calendar = (id) => /^c-calendar-/.test(id);
const calendarDays = {
  name: "calendrier-jours", on: calendar,
  async play(g) {
    await showCalendar(g); await g.record("depart");
    // Dans l'ordre : apres le choix, avant, dessus encore, puis un jour hors du mois.
    for (const i of [24, 10, 10, 18, 0]) { await g.click(await g.at(DAY, i)); await g.record(`jour ${i + 1}`); }
    await g.move(await g.at(DAY, 15)); await g.record("survol");
    for (const i of [2, 0]) { const nav = "[data-slot=calendar] nav button"; if (await g.count(nav)) { await g.click(await g.at(nav, i ? 1 : 0)); await g.record(i ? "mois suivant" : "mois precedent"); } }
  },
};
const calendarKeys = {
  name: "calendrier-clavier", on: calendar,
  async play(g) {
    await showCalendar(g);
    await g.focus(`${DAY}[tabindex="0"]`); await g.record("focus");
    for (const k of ["ArrowRight", "ArrowDown", "Enter", "ArrowLeft", "ArrowUp", "Home", "End", " ", "PageDown", "PageUp", "PageUp", "Shift+ArrowRight", "Shift+ArrowDown", "Shift+PageUp", "Enter", "Tab"]) { await g.key(k); await g.record(k === " " ? "Espace" : k, { shot: false }); }
    await g.record("fin");
  },
};
const calendarButtons = {
  name: "calendrier-boutons", on: calendar,
  async play(g) {
    await showCalendar(g);
    const others = "button:not(:is(td, nav, [data-slot=popover-trigger]) button):not([data-slot=popover-trigger])", n = Math.min(await g.count(others), 9);
    for (let i = 0; i < n; i++) {
      if (i >= await g.count(others)) break;
      await g.click(await g.at(others, i)); await g.wait(150); await g.record(`bouton ${i + 1}`);
      if (await g.count("[role=listbox]")) { await g.key("ArrowUp", "ArrowUp", "Enter"); await g.wait(150); await g.record(`bouton ${i + 1}, autre choix`); }
    }
  },
};

// ------------------------------------------------------------------ blocs de code
const LINE = "[data-code-line]";
const codeBlock = (id) => /^c-code-block-/.test(id);
// Le temps de finir les reponses qui arrivent en direct, et de charger la coloration de l'original.
const openCode = async (g) => { await g.open(); await g.wait(/-(3|4)$/.test(g.id) ? 6500 : 1500); };
const codePointer = {
  name: "code-pointeur", on: codeBlock,
  async play(g) {
    await openCode(g); await g.record("depart");
    for (const i of [1, 2]) { await g.move(await g.at(LINE, i)); await g.wait(250); await g.record(`survol ${i + 1}`); }
    await g.click(await g.at(LINE, 1)); await g.record("clic 2");
    await g.down(await g.at(LINE, 3, 0.8), { modifiers: 8 }); await g.up({ modifiers: 8 }); await g.record("Maj + clic 4");
    await g.click(await g.at(LINE, 2, 0.8)); await g.record("clic 3");
    const line = await g.at(LINE, 2, 0); await g.move([line[0] - 12, line[1]]); await g.record("marge");
    if (await g.count(slot("code-block-line-actions") + " button")) { await g.click(await g.at(slot("code-block-line-actions") + " button")); await g.wait(400); await g.record("action"); }
    await g.move(FAR); await g.wait(250); await g.record("pointeur parti");
  },
};
const codeKeys = {
  name: "code-clavier", on: codeBlock,
  async play(g) {
    await openCode(g); await g.focus(slot("code-block-viewport")); await g.record("focus");
    for (const k of ["ArrowDown", "ArrowDown", "Enter", "Shift+ArrowDown", "Shift+ArrowDown", "ArrowUp", " ", "End", "ArrowDown", "Shift+Enter", "Home", "ArrowUp", "Tab", "Shift+Tab", "Escape", "ArrowUp"]) { await g.key(k); await g.wait(350); await g.record(k === " " ? "Espace" : k, { shot: false }); }
    await g.record("fin");
  },
};
const codeButtons = {
  name: "code-boutons", on: codeBlock,
  async play(g) {
    await openCode(g);
    const n = Math.min(await g.count("button, [role=tab]"), 12);
    for (let i = 0; i < n; i++) {
      if (i >= await g.count("button, [role=tab]")) break;
      await g.reveal("button, [role=tab]", i); await g.click(await g.at("button, [role=tab]", i)); await g.wait(/-(3|4)$/.test(g.id) ? 6500 : 700); await g.record(`bouton ${i + 1}`);
    }
    if (await g.count("input")) { await g.click(await g.at("input")); for (const k of ["i", "n"]) { await g.key(k); await g.wait(400); await g.record(`frappe ${k}`); } }
  },
};

// ------------------------------------------------------------------ selecteur de dates
const dateSelector = (id) => /^c-date-selector-/.test(id);
const TABS = "[role=tab]", GRID = `${slot("scroll-area")} button`;
const openDates = async (g) => { if (!/-1$/.test(g.id)) { const b = slot(/-2$/.test(g.id) ? "popover-trigger" : "dialog-trigger"); await g.click(await g.at(b)); await g.wait(500); } };
const datePeriods = {
  name: "dates-periodes", on: dateSelector,
  async play(g) {
    await openDates(g); await g.record("ouvert");
    for (const tab of [5, 6, 7, 8]) {
      await g.click(await g.at(TABS, tab)); await g.wait(250); await g.record(`grandeur ${tab - 3}`);
      await g.click(await g.at(GRID, 1)); await g.wait(250); await g.record(`grandeur ${tab - 3}, choix`);
    }
    for (const tab of [1, 3]) { await g.click(await g.at(TABS, tab)); await g.wait(250); await g.record(`sens ${tab}`); }
    for (const i of [4, 1, 3]) { await g.click(await g.at(GRID, i)); await g.wait(250); await g.record(`annee ${i}`); }
    await g.click(await g.at(TABS, 5)); await g.wait(250);
    for (const i of [2, 7, 5]) { await g.click(await g.at(GRID, i)); await g.wait(250); await g.record(`mois ${i}`); }
    if (await g.count(".relative > button")) { await g.click(await g.at(".relative > button")); await g.wait(250); await g.record("efface"); }
    await g.click(await g.at(TABS, 4)); await g.wait(250); await g.record("retour aux jours");
  },
};
// L'original reconstruit ses boutons au survol : un clic trop rapide s'y perd.
const pickDay = async (g, i) => { await g.move(await g.at(DAY, i)); await g.wait(200); await g.click(await g.at(DAY, i)); };
const dateDays = {
  name: "dates-jours", on: dateSelector,
  async play(g) {
    await openDates(g);
    for (const i of [10, 10, 17]) { await g.click(await g.at(DAY, i)); await g.wait(250); await g.record(`jour ${i}`); }
    await g.click(await g.at(TABS, 3)); await g.wait(250); await g.record("entre");
    await pickDay(g, 12); await g.wait(250); await g.record("debut");
    for (const i of [15, 9]) { await g.move(await g.at(DAY, i)); await g.wait(250); await g.record(`survol ${i}`); }
    await pickDay(g, 9); await g.wait(250); await g.record("fin avant le debut");
    await pickDay(g, 11); await g.wait(250); await g.move(FAR); await g.record("nouveau debut");
    const nav = ".size-8\\.5";
    for (const i of [1, 2, 0, 0, 1, 0]) { await g.click(await g.at(nav, i)); await g.wait(250); await g.record(`navigation ${i}`); }
    const apply = `${slot("popover-content")} > div:last-child button, ${slot("dialog-footer")} button`;
    if (await g.count(apply)) {
      await g.click(await g.at(apply, 1)); await g.wait(600); await g.record("applique");
      await openDates(g); await g.record("rouvert");
      await g.click(await g.at(TABS, 1)); await g.wait(250); await g.click(await g.at(apply, 0)); await g.wait(600); await g.record("annule");
      await openDates(g); await g.record("rouvert apres annulation");
    }
  },
};
const dateTyping = {
  name: "dates-saisie", on: (id) => /^c-date-selector-[12]$/.test(id),
  async play(g) {
    await openDates(g);
    const field = `${slot("input")}`;
    for (const text of ["2025", "q3", "Q1 2024", "5/9/2025", "25/12/2024", "2026-2-3", "abc"]) {
      await g.click(await g.at(field)); await g.key("Control+a"); await g.key("Backspace"); await g.wait(150); await g.record(`vide avant ${text}`, { shot: false });
      for (const c of text) await g.key(c);
      await g.wait(250); await g.record(text);
      await g.key("Tab"); await g.wait(250); await g.record(`${text}, champ quitte`);
    }
  },
};
const dateLanguage = {
  name: "dates-langue", on: (id) => id === "c-date-selector-4",
  async play(g) {
    for (const i of [0, 3]) {
      await g.click(await g.at(slot("dropdown-menu-trigger"))); await g.wait(400); await g.record("menu");
      await g.click(await g.at(slot("dropdown-menu-item"), i)); await g.wait(500); await g.record(`langue ${i}`);
      await openDates(g); await g.click(await g.at(DAY, 8)); await g.wait(250); await g.record(`langue ${i}, jour`);
      await g.click(await g.at(`${slot("dialog-footer")} button`, 1)); await g.wait(600); await g.record(`langue ${i}, applique`);
    }
  },
};
const datePreset = {
  name: "dates-preparees", on: (id) => id === "c-combobox-25",
  async play(g) {
    const open = async () => { await g.click(await g.at(slot("combobox-trigger"))); await g.wait(400); };
    await open(); await g.record("liste");
    await g.click(await g.at(slot("combobox-item"), 2)); await g.wait(400); await g.record("fin de semaine");
    await open(); await g.record("liste, choix coche");
    await g.click(await g.at(slot("combobox-item"), 6)); await g.wait(800); await g.record("calendrier");
    await g.click(await g.at(DAY, 20)); await g.wait(250); await g.record("jour");
    await g.click(await g.at(`${slot("dialog-footer")} button`, 1)); await g.wait(600); await g.record("confirme");
    await open(); await g.record("liste, date libre");
    await g.click(await g.at(slot("combobox-item"), 0)); await g.wait(400); await g.record("sans date");
  },
};

// ------------------------------------------------------------------ tableaux de donnees
const grid = (id) => /^c-data-grid-/.test(id);
const HEAD = "thead th button:not([data-slot=checkbox])", BOX = "[data-slot=checkbox]", ITEM = "[role=menuitem],[role=menuitemcheckbox],[role=option]";
const PAGES = `${slot("data-grid-pagination")} button`;
const openGrid = async (g) => { await g.open(); if (/-34$/.test(g.id)) await g.wait(900); if (/-21$/.test(g.id)) { await g.click(await g.at(slot("button"))); await g.wait(150); } };
// Chrome ne recalcule pas toujours le survol quand la page bouge sous une souris immobile : un evenement sur place l'y oblige.
const STILL = [0, 0];
const gridHeads = {
  name: "grille-entetes", on: grid,
  async play(g) {
    await openGrid(g); await g.record("depart");
    const n = await g.count(HEAD);
    for (let i = 0; i < n; i++) {
      await openGrid(g);
      await g.click(await g.at(HEAD, i)); await g.wait(/-34$/.test(g.id) ? 700 : 350); await g.record(`entete ${i + 1}`);
      const items = await g.count(ITEM);
      if (!items) { for (const again of [2, 3]) { await g.click(await g.at(HEAD, i)); await g.wait(/-34$/.test(g.id) ? 700 : 120); await g.record(`entete ${i + 1}, clic ${again}`); } continue; }
      for (let j = 0; j < items; j++) {
        if (j) { await openGrid(g); await g.click(await g.at(HEAD, i)); await g.wait(350); }
        await g.click(await g.at(ITEM, j)); await g.wait(400); await g.slide(STILL, 1); await g.record(`entete ${i + 1}, choix ${j + 1}`);
        const nested = await g.count(ITEM);
        if (nested > items) { await g.click(await g.at(ITEM, nested - 1)); await g.wait(400); await g.slide(STILL, 1); await g.record(`entete ${i + 1}, choix ${j + 1}, dernier sous-choix`); }
      }
    }
  },
};
const gridPages = {
  name: "grille-pages", on: (id, html) => grid(id) && html.includes("data-grid-pagination"),
  async play(g) {
    await openGrid(g);
    const n = await g.count(PAGES);
    for (let i = n - 1; i >= 0; i--) { if (i < n - 1) await openGrid(g); await g.click(await g.at(PAGES, i)); await g.wait(/-34$/.test(g.id) ? 900 : 150); await g.record(`bouton ${i + 1}`); }
    await openGrid(g); await g.click(await g.at(PAGES, n - 1)); await g.wait(/-34$/.test(g.id) ? 900 : 150); await g.click(await g.at(PAGES, n - 1)); await g.wait(/-34$/.test(g.id) ? 900 : 150); await g.record("suivante deux fois");
    await openGrid(g); await g.click(await g.at(`${slot("data-grid-pagination")} ${slot("select-trigger")}`)); await g.wait(350); await g.record("tailles");
    await g.click(await g.at(ITEM, 1)); await g.wait(/-34$/.test(g.id) ? 1200 : 400); await g.record("deuxieme taille");
  },
};
const gridSelection = {
  name: "grille-selection", on: (id, html) => grid(id) && /data-slot="checkbox"/.test(html),
  async play(g) {
    await g.click(await g.at(BOX, 1)); await g.record("premiere ligne");
    await g.click(await g.at(BOX, 3)); await g.record("troisieme ligne");
    await g.click(await g.at(BOX, 0)); await g.record("toutes");
    await g.click(await g.at(BOX, 2)); await g.record("toutes sauf une");
    await g.click(await g.at(BOX, 0)); await g.record("toutes de nouveau");
    await g.click(await g.at(BOX, 0)); await g.record("aucune");
    await g.key("Tab"); await g.key(" "); await g.record("au clavier");
  },
};
const gridCells = {
  name: "grille-cellules", toasts: true, on: (id, html) => grid(id) && /<tbody[\s\S]*<button(?![^>]*checkbox)/.test(html) && !/-(14|31)$/.test(id),
  async play(g) {
    const CELL = "tbody button:not([data-slot=checkbox])", n = Math.min(await g.count(CELL), 4);
    for (let i = 0; i < n; i++) {
      await g.open(); await g.click(await g.at(CELL, i)); await g.wait(400); await g.record(`bouton ${i + 1}`);
      const items = await g.count(ITEM);
      for (let j = 0; j < items; j++) { if (j) { await g.open(); await g.click(await g.at(CELL, i)); await g.wait(400); } await g.click(await g.at(ITEM, j)); await g.wait(500); await g.record(`bouton ${i + 1}, choix ${j + 1}`, { shot: false }); }
      if (!items) { await g.click(await g.at(CELL, Math.min(i + 1, (await g.count(CELL)) - 1))); await g.wait(300); await g.record(`bouton ${i + 1} puis le suivant`); await g.click(await g.at(CELL, i)); await g.wait(300); await g.record(`bouton ${i + 1} encore`); }
    }
  },
};
const EDGE = ".cursor-col-resize";
const gridWidths = {
  name: "grille-largeurs", on: (id, html) => grid(id) && /cursor-col-resize/.test(html) && !/-(31|32)$/.test(id),
  async play(g) {
    await openGrid(g);
    const n = Math.min(await g.count(EDGE), 3);
    for (let i = 0; i < n; i++) for (const dx of [60, -90]) {
      await openGrid(g); await g.move(await g.at(EDGE, i)); await g.record(`bord ${i + 1} survole`);
      await g.down(); await g.slide([dx, 0], 6, 30); await g.record(`bord ${i + 1} tire de ${dx}`);
      await g.up(); await g.wait(100); await g.slide(STILL, 1); await g.record(`bord ${i + 1} lache`);
      await g.double(await g.at(EDGE, i)); await g.wait(100); await g.slide(STILL, 1); await g.record(`bord ${i + 1} double clic`);
    }
  },
};
const gridTools = {
  name: "grille-outils", toasts: true, on: (id) => /^c-data-grid-(20|21|22|23|29|33|34)$/.test(id),
  async play(g) {
    const TOOL = `${slot("card-header")} button, ${slot("frame-panel-header")} button`;
    const n = await g.count(TOOL);
    for (let i = 0; i < n; i++) {
      await openGrid(g); await g.click(await g.at(TOOL, i)); await g.wait(400); await g.record(`outil ${i + 1}`);
      const choice = `${ITEM},${slot("popover-content")} ${BOX}`, items = await g.count(choice);
      for (let j = 0; j < items; j++) { if (j) { await openGrid(g); await g.click(await g.at(TOOL, i)); await g.wait(400); } await g.click(await g.at(choice, j)); await g.wait(/-34$/.test(g.id) ? 1000 : 400); await g.record(`outil ${i + 1}, choix ${j + 1}`); }
    }
    if (/-(22|23|34)$/.test(g.id)) {
      await openGrid(g); await g.focus("input:not([type=checkbox])"); await g.key(..."ema"); await g.wait(/-34$/.test(g.id) ? 1100 : 100); await g.record("recherche");
      await g.key(..."zz"); await g.wait(/-34$/.test(g.id) ? 1100 : 100); await g.record("recherche vaine");
      await g.click(await g.at(/-34$/.test(g.id) ? `${slot("card-action")} ${slot("button")}` : slot("input-group") + " button")); await g.wait(/-34$/.test(g.id) ? 900 : 100); await g.record("recherche effacee");
      await openGrid(g); await g.click(await g.at(PAGES, (await g.count(PAGES)) - 1)); await g.wait(/-34$/.test(g.id) ? 900 : 100); await g.focus("input:not([type=checkbox])"); await g.key(..."ma"); await g.wait(/-34$/.test(g.id) ? 1100 : 100); await g.record("recherche depuis la page 2");
    }
  },
};
const gridScroll = {
  name: "grille-defilement", on: (id) => /^c-data-grid-(16|17|18|27|28|32)$/.test(id),
  async play(g) {
    const view = await g.at(slot("scroll-area-viewport"));
    for (const [dx, dy] of [[0, 150], [0, 400], [250, 0], [600, 0], [-300, -200]]) { await g.wheel(view, dx, dy); await g.wait(250); await g.record(`molette ${dx},${dy}`); await g.wait(1300); await g.record(`molette ${dx},${dy}, au repos`); }
  },
};

/** Tableaux dont seules les lignes visibles existent : defilement loin, tri en cours de route, suite chargee, sauts de colonnes. */
const gridVirtual = {
  name: "grille-virtuelle", on: (id) => /^c-data-grid-(27|28|32)$/.test(id),
  async play(g) {
    const view = async () => g.at(slot("scroll-area-viewport")), button = (i) => g.at(`${slot("card-header")} button`, i);
    await g.open(); await g.wait(200); await g.record("depart");
    for (const dy of [7, 900, 4000, 90000, -700, -90000]) { await g.wheel(await view(), 0, dy); await g.wait(60); await g.record(`molette ${dy}`, { shot: false }); await g.wait(1400); await g.record(`molette ${dy}, au repos`); }
    await g.wheel(await view(), 0, 2500); await g.wait(1400);
    await g.click(await g.at(HEAD, /-32$/.test(g.id) ? 1 : 0)); await g.wait(500); await g.record("trie au milieu");
    if (/-27$/.test(g.id)) return;
    await g.open(); await g.wait(200);
    if (/-28$/.test(g.id)) {
      for (let page = 2; page <= 4; page++) { await g.wheel(await view(), 0, 90000); await g.wait(300); await g.record(`suite ${page} demandee`); await g.wait(1300); await g.record(`suite ${page} recue`); }
      await g.click(await button(0)); await g.wait(300); await g.record("recommence");
      await g.wheel(await view(), 0, 90000); await g.wait(300); await g.click(await button(0)); await g.wait(1300); await g.record("recommence pendant un chargement");
      return;
    }
    for (const i of [1, 1, 1, 0, 1, 1, 1]) { await g.click(await button(i)); await g.wait(1500); await g.record(i ? "colonnes suivantes" : "colonnes precedentes"); }
    await g.wheel(await view(), -90000, 3000); await g.wait(1500); await g.record("retour a gauche, plus bas");
    await g.click(await button(0)); await g.wait(1500); await g.record("colonnes precedentes, depuis le debut");
  },
};

const GRIP = "button[aria-roledescription=sortable]";
/** Deplace par la poignee : souris, abandon, clavier puis doigt. `far` va d'un element a l'autre. */
const dragging = (name, on, far, keys) => ({
  name, on,
  async play(g) {
    const n = await g.count(GRIP), [dx, dy] = far, part = (k) => [dx * k, dy * k];
    for (const i of [0, n - 1]) for (const k of i ? [-0.4, -1.1, -2.5, -9] : [0.4, 1.1, 2.5, 9]) {
      await openGrid(g); await g.move(await g.at(GRIP, i)); await g.down(); await g.wait(60); await g.record(`poignee ${i + 1} prise`);
      await g.slide(part(k), 8, 20); await g.wait(300); await g.record(`poignee ${i + 1} tiree de ${k}`);
      await g.up(); await g.wait(400); await g.record(`poignee ${i + 1} posee a ${k}`);
    }
    await openGrid(g); await g.move(await g.at(GRIP, 0)); await g.down(); await g.slide(part(1.2), 8, 20); await g.slide(part(-1.2), 8, 20); await g.wait(300); await g.record("aller et retour"); await g.up(); await g.wait(300); await g.record("aller et retour, pose");
    await openGrid(g); await g.move(await g.at(GRIP, 0)); await g.down(); await g.slide([40, 40], 6, 20); await g.wait(300); await g.record("en biais");
    await g.slide(part(1.1), 6, 20); await g.wait(300); await g.key("Escape"); await g.wait(400); await g.record("abandon"); await g.up(); await g.wait(200); await g.record("abandon, relache");
    await openGrid(g); await g.focus(GRIP, 0); await g.key(" "); await g.wait(200); await g.record("clavier : prise");
    for (const [at, k] of [keys[0], keys[0], keys[0], keys[1]].entries()) { await g.key(k); await g.wait(700); await g.record(`clavier : ${k} ${at + 1}`); }
    await g.key(" "); await g.wait(400); await g.record("clavier : pose");
    await g.key("Enter"); await g.wait(200); await g.key(keys[0]); await g.wait(500); await g.key("Escape"); await g.wait(400); await g.record("clavier : abandon");
    await openGrid(g); await g.touch(await g.at(GRIP, 1)); await g.slide(part(1.1), 8, 20); await g.wait(300); await g.record("doigt"); await g.lift(); await g.wait(400); await g.record("doigt leve");
  },
});
const gridColumnDrag = dragging("grille-colonnes", (id) => id === "c-data-grid-13", [150, 0], ["ArrowRight", "ArrowLeft"]);
const gridRowDrag = dragging("grille-lignes", (id) => id === "c-data-grid-14", [0, 44], ["ArrowDown", "ArrowUp"]);

/** Feuille de calcul : plages, clavier, saisie, presse-papiers, menus et lignes. */
const at31 = (row, column) => `tr[data-row-id="${row}"] td[data-col-id=${column}]`;
const CTRL = { modifiers: 2 }, SHIFT = { modifiers: 8 }, RIGHT = { button: "right", buttons: 2 };
const sheet = (name, play) => ({ name: `feuille-${name}`, toasts: true, on: (id) => id === "c-data-grid-31", play });
const sheetPointer = sheet("souris", async (g) => {
  const cell = async (row, column, x = 0.5) => g.at(at31(row, column), 0, x);
  const drag = async (from, to, extra) => { await g.down(from, extra); await g.wait(40); await g.slide([to[0] - from[0], to[1] - from[1]], 8, 20); };
  await g.move(await cell(2, "name")); await g.record("survol");
  await g.click(await cell(2, "name")); await g.wait(100); await g.record("cellule");
  await g.click(await cell(4, "stock")); await g.wait(100); await g.record("autre cellule");
  await g.down(await cell(6, "price"), SHIFT); await g.up(SHIFT); await g.wait(250); await g.record("maj clic");
  await g.down(await cell(2, "sku"), CTRL); await g.up(CTRL); await g.wait(250); await g.record("ctrl clic");
  await g.down(await cell(5, "stock"), CTRL); await g.up(CTRL); await g.wait(250); await g.record("ctrl clic dedans");
  await g.open(); await drag(await cell(2, "stock"), await cell(5, "price")); await g.wait(250); await g.record("glisse");
  await g.up(); await g.wait(100); await g.record("glisse, lache");
  await g.wait(2100); await drag(await cell(6, "name"), await cell(7, "name"), CTRL); await g.up(CTRL); await g.wait(250); await g.record("seconde plage");
  await g.click(await cell(1, "price")); await g.wait(100); await g.record("retour a une cellule");
  await g.open(); await drag(await cell(6, "price"), await cell(3, "name")); await g.up(); await g.wait(250); await g.record("glisse a rebours");
  await g.click([640, 890]); await g.wait(100); await g.record("clic dehors");
  for (const [row, column, dx, dy] of [[2, "stock", 0, 110], [5, "stock", 0, -110], [2, "stock", 80, 0], [3, "name", 0, 60]]) {
    await g.open(); await g.click(await cell(row, column)); await g.wait(100);
    await g.down(await g.at("[data-slot=data-grid-cell-fill-handle]")); await g.slide([dx, dy], 8, 20); await g.wait(250); await g.record(`recopie ${column} ${dx},${dy}`);
    await g.up(); await g.wait(400); await g.record(`recopie ${column} ${dx},${dy}, lachee`);
  }
  await g.open(); await drag(await cell(2, "stock"), await cell(3, "price")); await g.up(); await g.wait(200);
  await g.down(await g.at("[data-slot=data-grid-cell-fill-handle]")); await g.slide([0, 120], 8, 20); await g.wait(150); await g.key("Escape"); await g.wait(2100); await g.record("recopie abandonnee"); await g.up(); await g.wait(200); await g.record("recopie abandonnee, lachee");
});
const sheetKeys = sheet("clavier", async (g) => {
  // Une plage affiche un message d'une seconde et demie : on laisse partir le precedent pour ne pas capturer sa fermeture.
  const step = async (key) => { if (/Shift\+|\+a$|Escape/.test(key)) await g.wait(2100); await g.key(key); await g.wait(120); await g.record(key); };
  await g.click(await g.at(at31(3, "name")));
  for (const key of ["ArrowDown", "ArrowRight", "ArrowRight", "ArrowUp", "ArrowLeft", "End", "Home", "Ctrl+End", "Ctrl+Home", "PageDown", "PageUp", "Ctrl+ArrowDown", "Ctrl+ArrowRight", "Ctrl+ArrowUp", "Ctrl+ArrowLeft"]) await step(key);
  for (const key of ["Shift+ArrowDown", "Shift+ArrowRight", "Shift+ArrowRight", "Shift+ArrowUp", "Ctrl+Shift+ArrowDown", "Shift+Home", "Shift+End", "Tab", "Shift+Tab", "Ctrl+a", "ArrowDown", "Escape", "ArrowDown", "Escape", "Escape"]) await step(key);
  await g.open(); for (const key of ["Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "ArrowDown", "ArrowDown", "Shift+Tab", "Shift+Tab"]) await step(key);
  await g.open(); await g.click(await g.at(at31(2, "name"))); await step("Delete"); await g.wait(200);
  await step("ArrowRight"); await step("Backspace"); await step("ArrowRight"); await step("Delete"); await step("End"); await step("Delete"); await g.wait(300); await g.record("effacement refuse");
});
const sheetTyping = sheet("saisie", async (g) => {
  const cell = async (row, column) => g.at(at31(row, column)), type = async (text) => { await g.key(...text); await g.wait(100); };
  await g.click(await cell(2, "name")); await g.key("Enter"); await g.wait(150); await g.record("entree ouvre");
  await type("zz"); await g.record("texte ajoute"); await g.key("Enter"); await g.wait(200); await g.record("entree valide");
  await type("ab"); await g.record("tape sur la cellule"); await g.key("Tab"); await g.wait(200); await g.record("tabulation valide");
  await g.click(await cell(4, "name")); await g.key("F2"); await g.wait(150); await type("long text that wraps on several lines of the cell"); await g.record("texte long"); await g.key("Escape"); await g.wait(200); await g.record("echap abandonne");
  await g.double(await cell(5, "stock")); await g.wait(200); await g.record("double clic"); await type("7"); await g.click(await cell(6, "name")); await g.wait(250); await g.record("clic ailleurs valide");
  await g.click(await cell(3, "price")); await type("x"); await g.key("Enter"); await g.wait(400); await g.record("prix refuse");
  await g.click(await cell(3, "price")); await type("12"); await g.key("Shift+Enter"); await g.wait(250); await g.record("maj entree");
  await g.click(await cell(6, "sku")); await type("q"); await g.record("colonne figee"); await g.key("Enter"); await g.wait(150); await g.record("colonne figee, entree");
  await g.click(await cell(6, "status")); await g.wait(300); await g.record("premier clic sur le statut"); await g.click(await cell(6, "status")); await g.wait(300); await g.record("statut au clic"); await g.key("ArrowDown"); await g.key("Enter"); await g.wait(400); await g.record("statut choisi");
});
const sheetClipboard = sheet("presse-papiers", async (g) => {
  const cell = async (row, column, x = 0.5) => g.at(at31(row, column), 0, x);
  const range = async (a, b) => { await g.click(await cell(...a)); await g.wait(60); await g.down(await cell(...b), SHIFT); await g.up(SHIFT); await g.wait(120); };
  await g.clipboard(); await range([2, "sku"], [4, "status"]); g.note("copie", await g.copy()); await g.wait(350); await g.record("copie");
  await g.click(await cell(6, "stock")); await g.paste("5\t12.5\n8\t3"); await g.wait(350); await g.record("collage de deux lignes");
  await g.click(await cell(3, "name")); await g.paste("One\tMaya Chen, nobody\tJan 5, 2026\tx\t4\tArchived"); await g.wait(400); await g.record("collage partiel");
  await g.click(await cell(7, "sku")); await g.paste("A\tB"); await g.wait(400); await g.record("collage sur une colonne figee");
  await g.open(); await range([2, "stock"], [5, "stock"]); await g.paste("9"); await g.wait(350); await g.record("une valeur partout");
  await range([2, "stock"], [3, "price"]); g.note("coupe", await g.copy("cut")); await g.wait(400); await g.record("coupe");
  await g.click(await cell(7, "name")); await g.paste('"deux\nlignes"'); await g.wait(350); await g.record("cellule sur deux lignes");
  await g.click(await cell(7, "name")); g.note("copie citee", await g.copy()); await g.wait(350); await g.record("copie d'une cellule");
  await g.click(await cell(6, "stock")); await g.paste("1\n2\n3\n4"); await g.wait(350); await g.record("collage qui deborde");
});
const sheetMenu = sheet("menu", async (g) => {
  const right = async (row, column, x = 0.5) => { await g.down(await g.at(at31(row, column), 0, x), RIGHT); await g.up(RIGHT); await g.wait(350); };
  await g.clipboard(); await right(3, "name"); await g.record("menu"); await g.key("Escape"); await g.wait(300); await g.record("menu ferme");
  await right(4, "status"); await g.record("menu sur une liste"); await g.key("Escape"); await g.wait(300);
  await right(5, "team"); await g.record("menu sur l'equipe"); await g.key("Escape"); await g.wait(300);
  for (let i = 0; i < 6; i++) {
    await g.open(); await g.clipboard(); await right(3, "name"); await g.click(await g.at(ITEM, i)); await g.wait(500); await g.record(`choix ${i + 1}`); g.note(`choix ${i + 1}, ecrit`, await g.written());
    if (i === 5) { await g.click(await g.at(`${slot("alert-dialog-footer")} button`, 0)); await g.wait(400); await g.record("suppression annulee"); await right(3, "stock"); await g.click(await g.at(ITEM, 5)); await g.wait(400); await g.click(await g.at(`${slot("alert-dialog-footer")} button`, 1)); await g.wait(500); await g.record("ligne supprimee"); }
  }
  await g.open(); await g.clipboard(); await g.click(await g.at(at31(2, "stock"))); await g.down(await g.at(at31(4, "price")), SHIFT); await g.up(SHIFT); await g.wait(150);
  await right(3, "stock"); await g.record("menu dans la plage"); await g.click(await g.at(ITEM, 1)); await g.wait(400); await g.record("plage copiee"); g.note("plage ecrite", await g.written());
  await right(3, "stock"); await g.click(await g.at(ITEM, 2)); await g.wait(400); await g.record("plage effacee");
  await g.open(); await g.down(await g.at("thead th", 1), RIGHT); await g.up(RIGHT); await g.wait(300); await g.record("clic droit sur l'entete");
});
const sheetRows = sheet("lignes", async (g) => {
  const add = async () => { await g.click(await g.at(`${slot("card-action")} button`)); await g.wait(500); };
  await add(); await g.record("ligne ajoutee"); await g.key(..."Nouveau"); await g.wait(100); await g.record("nom tape"); await g.key("Enter"); await g.wait(250); await g.record("nom valide");
  await add(); await g.record("seconde ligne ajoutee");
  await g.click(await g.at(HEAD, 0)); await g.wait(350); await g.record("entete produit"); await g.click(await g.at(ITEM, 0)); await g.wait(400); await g.record("trie");
  await add(); await add(); await g.record("seconde page"); await g.click(await g.at(PAGES, 1)); await g.wait(250); await g.record("premiere page");
});
const sheetControls = sheet("controles", async (g) => {
  const inside = (row, column, selector) => `${at31(row, column)} ${selector}`;
  await g.click(await g.at(inside(2, "restock", "button"))); await g.wait(400); await g.record("premier clic sur la date"); await g.click(await g.at(inside(2, "restock", "button"))); await g.wait(400); await g.record("calendrier"); await g.click(await g.at(DAY, 12)); await g.wait(400); await g.record("jour choisi");
  await g.click(await g.at(at31(3, "restock"), 0, 0.95)); await g.key("Enter"); await g.wait(400); await g.record("calendrier au clavier"); await g.key("Escape"); await g.wait(300); await g.record("calendrier ferme");
  await g.click(await g.at(inside(2, "team", "input"))); await g.wait(400); await g.record("premier clic sur l'equipe"); await g.click(await g.at(inside(2, "team", "input"))); await g.wait(400); await g.record("equipe ouverte"); await g.click(await g.at(ITEM, 3)); await g.wait(300); await g.record("membre ajoute");
  await g.click(await g.at(ITEM, 0)); await g.wait(300); await g.record("membre bascule"); await g.key("Escape"); await g.wait(300); await g.record("equipe fermee");
  await g.click(await g.at(inside(5, "team", "button"))); await g.wait(200); await g.click(await g.at(inside(5, "team", "button"))); await g.wait(300); await g.record("membre retire");
  await g.click(await g.at(at31(5, "stock"))); await g.key("ArrowLeft", "ArrowLeft"); await g.key("Enter"); await g.wait(400); await g.record("equipe au clavier"); await g.key(..."zz"); await g.wait(200); await g.record("equipe, recherche vaine"); await g.key("Escape"); await g.wait(300); await g.record("equipe, echap");
  await g.click(await g.at(at31(5, "price"))); await g.key("ArrowRight", "Enter"); await g.wait(400); await g.record("statut au clavier"); await g.key("ArrowDown", "Enter"); await g.wait(400); await g.record("statut au clavier, choisi");
});

// ------------------------------------------------------------------ couleurs
const AREA = slot("color-picker-area"), TRACK = slot("color-picker-slider"), WHEEL = slot("color-picker-wheel-track"), CHIP = slot("color-picker-swatch-item");
const PICKER = ":is([data-slot=color-picker-trigger], [data-slot=color-picker-input-trigger])", COLOR_FIELD = "input[data-slot=input-group-control]:not([readonly])";
const color = (name, only, play) => ({ name: `couleur-${name}`, on: (id) => new RegExp(`^c-color-picker-(${only})$`).test(id), play });
const unfold = async (g, i = 0) => { await g.open(); if (await g.count(PICKER)) { await g.click(await g.at(PICKER, i)); await g.wait(350); } };
const retype = async (g, text) => { await g.key("Ctrl+a", ...text); await g.wait(60); };
const colorPointer = color("pointeur", "\\d+", async (g) => {
  await unfold(g); await g.record("depart");
  if (await g.count(AREA)) {
    await g.down(await g.at(AREA, 0, 0.3, 0.7)); await g.wait(60); await g.record("carre, appui"); await g.slide([61, -43]); await g.record("carre, glisse");
    await g.slide([600, 400]); await g.record("carre, hors du cadre"); await g.up(); await g.wait(120); await g.record("carre, relache");
  }
  if (await g.count(WHEEL)) {
    for (const [x, y] of [[0.5, 0.03], [0.97, 0.5], [0.2, 0.85]]) { await g.click(await g.at(WHEEL, 0, x, y)); await g.wait(80); await g.record(`roue ${x} ${y}`); }
    await g.click(await g.at(WHEEL, 0, 0.5, 0.125)); await g.wait(80); await g.record("roue, dans le trou");
    await g.down(await g.at(WHEEL, 0, 0.97, 0.5)); await g.slide([-200, 60]); await g.record("roue, glisse"); await g.up(); await g.wait(80); await g.record("roue, relache");
  }
  for (let i = 0, n = Math.min(await g.count(TRACK), 4); i < n; i++) {
    const tall = (await g.read(TRACK, i, "data-orientation")) === "vertical";
    await g.click(await g.at(TRACK, i, ...(tall ? [0.5, 0.27] : [0.27, 0.5]))); await g.wait(100); await g.record(`piste ${i + 1}, clic`);
    await g.down(await g.at(TRACK, i, ...(tall ? [0.5, 0.6] : [0.6, 0.5]))); await g.slide(tall ? [0, -37] : [37, 0]); await g.record(`piste ${i + 1}, glisse`); await g.slide(tall ? [0, 500] : [-500, 0]); await g.up(); await g.wait(100); await g.record(`piste ${i + 1}, bout`);
  }
});
const colorKeys = color("clavier", "1|6|8|11|12", async (g) => {
  await unfold(g);
  for (const part of [AREA, WHEEL, TRACK]) for (let i = 0, n = Math.min(await g.count(part), 4); i < n; i++) {
    await g.focus(part, i); await g.record(`${part} ${i}, focus`);
    for (const k of ["ArrowRight", "Shift+ArrowRight", "ArrowUp", "Shift+ArrowDown", "PageDown", "PageUp", "ArrowLeft", "End", "ArrowRight", "ArrowDown", "Home", "ArrowLeft", "Shift+ArrowUp", "a"]) { await g.key(k); await g.record(`${part} ${i}, ${k}`, { shot: k === "End" }); }
  }
});
const colorFields = color("champs", "1|6|8|11", async (g) => {
  const read = async (i, name, texts) => {
    for (const text of texts) { await g.focus(COLOR_FIELD, i); await retype(g, text); await g.record(`${name}, tape ${text}`, { shot: false }); await g.key("Enter"); await g.wait(60); await g.record(`${name}, lit ${text}`, { shot: false }); }
    for (const k of ["ArrowUp", "Shift+ArrowUp", "ArrowDown", "PageDown", "PageUp"]) { await g.key(k); await g.record(`${name}, ${k}`, { shot: false }); }
    await retype(g, "12"); await g.key("ArrowUp"); await g.record(`${name}, pas depuis la saisie`, { shot: false }); await retype(g, "7"); await g.key("Escape"); await g.wait(150); await g.record(`${name}, echap`);
    await retype(g, "9"); await g.key("Tab"); await g.wait(60); await g.record(`${name}, tab`, { shot: false });
  };
  const TEXTS = ["50", "12,5", "-30", "400", "10%", "0.25turn", "abc", ".5", ""];
  const FORMAT = slot("color-picker-format-trigger");
  if (await unfold(g), await g.count(FORMAT)) {
    const start = await g.count(COLOR_FIELD); await g.click(await g.at(FORMAT)); await g.wait(300); const n = await g.count("[role=menuitemradio]"); await g.record("menu des formats");
    for (let f = 0; f < n; f++) {
      await unfold(g); await g.click(await g.at(FORMAT)); await g.wait(300); await g.click(await g.at("[role=menuitemradio]", f)); await g.wait(350); await g.record(`format ${f + 1}`);
      const outside = await g.count(`${slot("color-picker-input")} input`), count = await g.count(COLOR_FIELD) - outside;
      for (let i = 0; i < count; i++) await read(i + outside, `format ${f + 1}, champ ${i + 1}`, f ? TEXTS : ["f00", "#00ff0080", "abcd", "zz", "123456789", ""]);
    }
    g.note("champs au depart", start);
  } else for (let i = 0, n = await g.count(COLOR_FIELD); i < n; i++) await read(i, `champ ${i + 1}`, TEXTS);
});
const colorChips = color("pastilles", "1|5|9|10", async (g) => {
  for (let m = 0, menus = (await g.count(CHIP)) ? 1 : await g.count(PICKER); m < menus; m++) {
    const start = async () => { await g.open(); if (!(await g.count(CHIP))) { await g.click(await g.at(PICKER, m)); await g.wait(350); } };
    await start(); await g.record(`liste ${m + 1}`);
    await g.click(await g.at(CHIP, 2)); await g.wait(350); await g.record(`liste ${m + 1}, clic`);
    await start(); await g.focus(slot("color-picker-swatches")); await g.record(`liste ${m + 1}, focus`);
    for (const k of ["ArrowRight", "ArrowDown", "ArrowLeft", "End", "ArrowRight", "Home", "ArrowUp", "ArrowDown", "Enter"]) { await g.key(k); await g.wait(k === "Enter" ? 350 : 180); await g.record(`liste ${m + 1}, ${k}`); }
    await start(); const clear = slot("color-picker-clear"); if (await g.count(clear)) { await g.click(await g.at(clear)); await g.wait(350); await g.record(`liste ${m + 1}, efface`); }
  }
});
const colorCopy = color("copie", "\\d+", async (g) => {
  const COPY = slot("color-picker-copy"), DROPPER = slot("color-picker-eye-dropper");
  await unfold(g); await g.clipboard();
  for (let i = 0, n = await g.count(COPY); i < n; i++) { await g.click(await g.at(COPY, i)); await g.wait(200); await g.record(`copie ${i + 1}`); g.note(`ecrit ${i + 1}`, await g.written()); }
  await g.wait(1600); await g.record("confirmation finie");
  for (const part of [AREA, TRACK, COLOR_FIELD, PICKER]) if (await g.count(part)) { await g.clipboard(); await g.focus(part); await g.key("Ctrl+c"); await g.wait(120); g.note(`${part}, ctrl c`, await g.written()); await g.record(`${part}, ctrl c`, { shot: false }); }
  if (await g.count(DROPPER)) for (const hex of ["#12ab9f", ""]) { await g.dropper(hex); await g.click(await g.at(DROPPER)); await g.wait(200); await g.record(`pipette ${hex}`); }
});
const colorTyping = color("saisie", "3|14|15", async (g) => {
  const FIELD_IN = `${slot("color-picker-input")} input`;
  await g.click(await g.at(FIELD_IN)); await g.record("focus");
  for (const text of ["tomato", "#0f08", "hsl(210 50% 40%)", "oklch(0.7 0.1 200)", "color-mix(in srgb, red, blue)", "light-dark(red, blue)", "CanvasText", "var(--primary)", "inherit", "currentColor", "nimporte", "  teal  ", "TEAL", ""]) {
    await retype(g, text); await g.record(`tape ${text}`, { shot: false }); await g.key("Enter"); await g.wait(80); await g.record(`lit ${text}`);
  }
  await retype(g, "red"); await g.key("Escape"); await g.wait(80); await g.record("echap"); await retype(g, "lime"); await g.key("Alt+ArrowDown"); await g.wait(350); await g.record("alt bas");
  for (let i = 0; i < 12; i++) { await g.key("Tab"); await g.wait(60); await g.record(`tab ${i + 1}`, { shot: false }); }
  await g.key("Shift+Tab"); await g.wait(60); await g.record("maj tab", { shot: false }); await g.key("Escape"); await g.wait(300); await g.record("panneau ferme");
});
const colorOwn = color("actions", "5|10|13|14|15", async (g) => {
  await g.clipboard();
  const button = (i) => g.at(slot("button"), i);
  if (g.id.endsWith("-5")) { await g.click(await g.at("#label-name")); await retype(g, "  "); await g.record("nom vide"); await retype(g, "Bug"); await g.record("nom"); await g.click(await g.at(PICKER)); await g.wait(350); await g.click(await g.at(AREA, 0, 0.4, 0.4)); await g.wait(120); await g.record("couleur libre"); await g.key("Escape"); await g.wait(300); await g.record("ferme"); await g.click(await g.at(CHIP, 0)); await g.wait(150); await g.record("retour a une pastille"); }
  if (g.id.endsWith("-10")) { await g.click(await g.at(slot("toggle"))); await g.wait(150); await g.record("gras"); await g.click(await g.at(PICKER, 0)); await g.wait(300); await g.click(await g.at(PICKER, 1)); await g.wait(350); await g.record("d'un menu a l'autre"); await g.key("Escape"); await g.wait(300); await g.record("echap"); }
  if (g.id.endsWith("-13")) { await g.click(await button(0)); await g.wait(150); await g.record("bouton"); for (let i = 0, n = await g.count("[aria-label^=Swap]"); i < n; i++) { await g.click(await g.at("[aria-label^=Swap]")); await g.wait(300); await g.record("echange 1"); await g.click(await g.at("[aria-label^=Swap]")); await g.wait(200); await g.record("echange 2"); } }
  if (g.id.endsWith("-14")) { await g.click(await button(0)); await g.wait(200); await g.record("copie"); g.note("css", await g.written()); await g.click(await g.at(`${slot("color-picker-input")} input`)); await retype(g, "teal"); await g.key("Enter"); await g.wait(100); await g.record("autre base"); await retype(g, ""); await g.key("Ctrl+a", "Delete", "Enter"); await g.wait(100); await g.record("sans base"); }
  if (g.id.endsWith("-15")) {
    const save = "button[type=submit]", reset = "button[type=reset]";
    await g.click(await g.at(save)); await g.wait(150); await g.record("refuse"); await g.click(await g.at(`${slot("color-picker-input")} input`)); await retype(g, "#0af"); await g.key("Enter"); await g.wait(200); await g.record("entree"); await g.click(await g.at(save)); await g.wait(150); await g.record("envoye");
    await g.click(await g.at(reset)); await g.wait(150); await g.record("reinitialise"); await g.click(await g.at(save)); await g.wait(150); await g.record("refuse encore"); await g.click(await g.at(PICKER)); await g.wait(350); await g.click(await g.at(AREA, 0, 0.8, 0.3)); await g.wait(150); await g.record("choisi au carre");
  }
});

// ------------------------------------------------------------------ heures
const CLOCK = ":is([data-slot=time-picker-trigger], [data-slot=time-picker-input-trigger])", COLUMN = slot("time-picker-column-list");
const hours = (name, only, play) => ({ name: `heure-${name}`, on: (id) => new RegExp(`^c-time-picker-(${only})$`).test(id), play });
const unroll = async (g, i = 0) => { if (await g.count(CLOCK)) { await g.click(await g.at(CLOCK, i)); await g.wait(350); } };
const foot = async (g, name) => { const part = slot(`time-picker-${name}`); if (await g.count(part)) { await g.click(await g.at(part)); await g.wait(350); await g.record(name); } };
const hoursPointer = hours("pointeur", "\\d+", async (g) => {
  await g.clock("2026-03-05T16:38:47"); await unroll(g); await g.record("depart");
  for (let c = 0, n = await g.count(COLUMN); c < n; c++) {
    for (const y of [0.9, 0.1, 0.5]) { await g.click(await g.at(COLUMN, c, 0.5, y)); await g.wait(80); await g.record(`colonne ${c + 1}, clic ${y}`); }
    for (const dy of [70, 5000, -9000]) { await g.wheel(await g.at(COLUMN, c), 0, dy); await g.wait(250); await g.record(`colonne ${c + 1}, molette ${dy}`); }
    await g.click(await g.at(COLUMN, c, 0.5, 0.9)); await g.wait(80); await g.record(`colonne ${c + 1}, clic en haut de liste`);
  }
  await foot(g, "now"); await foot(g, "clear"); await g.click(await g.at(COLUMN, 0, 0.5, 0.9)); await g.wait(80); await g.record("choix depuis vide"); await foot(g, "confirm");
  await unroll(g); await g.record("rouvert"); await g.key("Escape"); await g.wait(300); await g.record("echap");
});
const hoursKeys = hours("clavier", "1|2|4|5|6|7|9|13", async (g) => {
  await g.clock("2026-03-05T16:38:47"); await unroll(g);
  for (let c = 0, n = await g.count(COLUMN); c < n; c++) {
    await g.focus(COLUMN, c); await g.record(`colonne ${c + 1}, focus`);
    for (const k of ["ArrowDown", "ArrowUp", "PageDown", "PageDown", "End", "ArrowDown", "PageUp", "Home", "ArrowUp", "1", "4", "9", "3", "0", "0", "7", "a", "p", "p", "x", " "]) { await g.key(k); await g.record(`colonne ${c + 1}, ${k}`, { shot: k === "End" }); }
    await g.wait(1100); await g.key("5"); await g.record(`colonne ${c + 1}, 5 plus tard`, { shot: false });
  }
  await g.key("ArrowLeft"); await g.record("gauche"); await g.key("ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft"); await g.record("tout a gauche"); await g.key("ArrowRight"); await g.record("droite");
  for (let i = 0; i < 8; i++) { await g.key("Tab"); await g.wait(60); await g.record(`tab ${i + 1}`, { shot: false }); }
  for (let i = 0; i < 3; i++) { await g.key("Shift+Tab"); await g.wait(60); await g.record(`maj tab ${i + 1}`, { shot: false }); }
  if (await g.count(slot("time-picker-clear"))) { await foot(g, "clear"); await g.key("ArrowDown"); await g.record("bas depuis vide"); await foot(g, "clear"); await g.key(" "); await g.record("espace depuis vide"); await foot(g, "clear"); await g.key("Enter"); await g.wait(350); await g.record("entree depuis vide"); }
  await unroll(g); await g.focus(COLUMN, 0); await g.key("ArrowDown", "Alt+ArrowUp"); await g.wait(350); await g.record("alt haut");
});
const hoursTyping = hours("saisie", "3", async (g) => {
  const FIELD_IN = `${slot("time-picker-input")} input`;
  await g.clock("2026-03-05T16:38:47"); await g.click(await g.at(FIELD_IN)); await g.record("focus");
  await g.key("ArrowUp"); await g.record("haut depuis vide"); await retype(g, ""); await g.key("Ctrl+a", "Delete", "Enter"); await g.wait(60); await g.record("vide"); await g.key("ArrowDown"); await g.record("bas depuis vide");
  for (const text of ["930", "0932", "14:30", "2:30 pm", "2p", "12 a.m.", "14h30", "14.33", "23:59", "24:00", "abc", "9:3", "7"]) { await retype(g, text); await g.record(`tape ${text}`, { shot: false }); await g.key("Enter"); await g.wait(60); await g.record(`lit ${text}`); }
  for (const k of ["ArrowUp", "ArrowDown", "ArrowDown"]) { await g.key(k); await g.record(k, { shot: false }); }
  await retype(g, "11:58"); await g.key("ArrowUp"); await g.record("pas depuis la saisie", { shot: false }); await retype(g, "8"); await g.key("Escape"); await g.wait(80); await g.record("echap");
  await retype(g, "16:20"); await g.key("Tab"); await g.wait(80); await g.record("tab"); await g.key("Shift+Tab"); await retype(g, "17"); await g.key("Alt+ArrowDown"); await g.wait(350); await g.record("alt bas");
  for (let i = 0; i < 7; i++) { await g.key("Tab"); await g.wait(60); await g.record(`tab ${i + 1}`, { shot: false }); }
  await g.key("Escape"); await g.wait(300); await g.record("panneau ferme"); await g.key("Ctrl+a", "Delete", "Tab"); await g.wait(80); await g.record("efface");
});
const hoursOwn = hours("actions", "8|10|11|12|13", async (g) => {
  const pick = async (c, y) => { await g.click(await g.at(COLUMN, c, 0.5, y)); await g.wait(80); };
  await g.clock("2026-03-05T16:38:47");
  if (g.id.endsWith("-8")) {
    await unroll(g, 0); await pick(0, 0.9); await g.record("debut plus tard"); await g.focus(COLUMN, 0); await g.key("End"); await g.record("debut au plus tard"); await g.key("Escape"); await g.wait(300);
    await unroll(g, 1); await g.record("fin"); await pick(1, 0.9); await g.record("fin, minutes"); await unroll(g, 0); await g.record("d'un panneau a l'autre"); await foot(g, "clear"); await g.record("debut vide"); await pick(0, 0.5); await g.record("debut remis");
  }
  if (g.id.endsWith("-10")) {
    await unroll(g); await pick(0, 0.9); await g.record("en attente"); await g.key("Escape"); await g.wait(300); await g.record("abandonne"); await unroll(g); await g.record("rouvert"); await pick(1, 0.9); await foot(g, "confirm");
    await unroll(g); await foot(g, "now"); await g.click([1200, 850]); await g.wait(300); await g.record("clic dehors"); await unroll(g); await foot(g, "clear"); await g.record("vide en attente"); await g.key("Enter"); await g.wait(350); await g.record("entree sur vide");
    await unroll(g); await foot(g, "now"); await g.focus(COLUMN, 0); await g.key("Alt+ArrowUp"); await g.wait(350); await g.record("alt haut retient");
  }
  if (g.id.endsWith("-11")) for (let t = 0; t < 4; t++) {
    await g.click(await g.at("[role=tab]", t)); await g.wait(250); await g.record(`langue ${t + 1}`); await pick(0, 0.9); await g.record(`langue ${t + 1}, clic`);
    await g.focus(COLUMN, t === 2 ? 1 : 0); for (const k of ["2", "ArrowRight", "ArrowDown", "ArrowRight", "ArrowLeft"]) { await g.key(k); await g.record(`langue ${t + 1}, ${k}`, { shot: false }); }
    await foot(g, "clear"); await g.record(`langue ${t + 1}, vide`); await foot(g, "now");
  }
  if (g.id.endsWith("-12")) {
    const save = "button[type=submit]", reset = "button[type=reset]", send = async (button, name) => { await g.click(await g.at(button)); await g.wait(150); await g.record(name); };
    await send(save, "refuse"); await unroll(g); await g.record("ouvert"); await pick(0, 0.5); await g.record("choisi"); await g.key("Escape"); await g.wait(300); await send(save, "envoye"); await send(reset, "reinitialise"); await send(save, "refuse encore");
  }
  if (g.id.endsWith("-13")) {
    const go = "[data-slot=card-footer] button";
    await g.click(await g.at(go)); await g.wait(100); await g.record("programme"); await pick(0, 0.9); await g.record("heure changee"); await g.click(await g.at("[data-day] button, button[data-day]", 12)); await g.wait(100); await g.record("jour change"); await g.click(await g.at(go)); await g.wait(100); await g.record("reprogramme");
  }
});

// ------------------------------------------------------------------ texte libre avec suggestions
const GUESS = slot("autocomplete-input"), HINT = slot("autocomplete-item");
const guess = (name, only, play) => ({ name: `suggestion-${name}`, on: (id) => new RegExp(`^c-autocomplete-(${only})$`).test(id), play });
const guessKeys = guess("clavier", "1|3|5|7|12", async (g) => {
  await g.focus(GUESS); await g.record("focus");
  for (const k of ["F", "e", "x", "Backspace", "Backspace", "Backspace"]) { await g.key(k); await g.wait(300); await g.record(`tape ${k}`); }
  for (const k of ["c", "o", "m"]) { await g.key(k); await g.wait(300); } await g.record("com");
  for (const k of ["ArrowDown", "ArrowDown", "ArrowUp", "ArrowUp", "ArrowUp", "Home", "End", "PageDown", "ArrowLeft", "ArrowDown", "p", "ArrowDown", "Enter"]) { await g.key(k); await g.wait(k === "Enter" ? 350 : 60); await g.record(`com, ${k}`, { shot: k === "Enter" || k === "End" }); }
  await g.key("ArrowDown"); await g.wait(350); await g.record("rouvre au bas"); await g.key("ArrowDown", "Escape"); await g.wait(350); await g.record("echap"); await g.key("Escape"); await g.wait(100); await g.record("echap ferme");
  await g.key("ArrowDown"); await g.wait(350); await g.record("bas depuis vide"); await g.key("ArrowDown", "ArrowDown"); await g.record("deuxieme"); await g.key("Escape"); await g.wait(350); await g.key("ArrowUp"); await g.wait(350); await g.record("haut depuis vide"); await g.key("ArrowUp"); await g.record("dernier"); await g.key("ArrowDown"); await g.record("apres le dernier"); await g.key("Enter"); await g.wait(350); await g.record("entree");
  await retype(g, "bug"); await g.wait(300); await g.record("bug"); await g.key("Enter"); await g.wait(350); await g.record("entree sur bug"); await retype(g, "  fix "); await g.wait(300); await g.record("espaces autour"); await g.key("Tab"); await g.wait(350); await g.record("tab");
  await g.key("Shift+Tab"); await g.wait(60); await g.record("maj tab"); await g.key("Ctrl+a", "Delete", " "); await g.wait(300); await g.record("espace seul"); await g.paste("Docs"); await g.wait(300); await g.record("collage"); await g.key("Alt+ArrowUp"); await g.wait(350); await g.record("alt haut"); await g.key("Alt+ArrowDown"); await g.wait(350); await g.record("alt bas");
});
const guessPointer = guess("pointeur", "1|2|3|5|6|7|10|11", async (g) => {
  const OPEN = slot("autocomplete-trigger"), CLEAR = slot("autocomplete-clear");
  await g.click(await g.at(GUESS)); await g.wait(300); await g.record("clic");
  if (g.id.endsWith("-2")) { await g.key("f", "ArrowDown"); await g.wait(300); await g.record("inactif"); return; }
  await g.key("c"); await g.wait(300); await g.record("c"); await g.move(await g.at(HINT, 1)); await g.record("survol"); await g.move(await g.at(HINT, 3)); await g.record("survol suivant"); await g.key("ArrowDown"); await g.record("bas apres survol"); await g.click(await g.at(GUESS)); await g.wait(300); await g.record("clic dans le champ, ouvert");
  await g.wheel(await g.at(HINT, 2), 0, 300); await g.wait(250); await g.record("molette"); await g.move(FAR); await g.record("pointeur parti"); await g.click(FAR); await g.wait(350); await g.record("clic dehors");
  await g.click(await g.at(GUESS)); await g.key("ArrowDown"); await g.wait(350); await g.click(await g.at(HINT, 2)); await g.wait(350); await g.record("choisi"); await g.click(await g.at(GUESS)); await g.key("Backspace"); await g.wait(300); await g.record("une lettre en moins");
  await g.down(await g.at(HINT, 0)); await g.record("appui"); await g.move(FAR); await g.up(); await g.wait(350); await g.record("relache dehors");
  if (await g.count(CLEAR)) { await g.move(await g.at(CLEAR)); await g.record("survol de la croix"); await g.click(await g.at(CLEAR)); await g.wait(350); await g.record("efface"); await g.key("f"); await g.wait(300); await g.record("f"); await g.click(await g.at(CLEAR)); await g.wait(350); await g.record("efface, liste ouverte"); await g.key("Escape"); await g.wait(350); await g.record("echap"); }
  else { await g.key("Ctrl+a", "Delete", "Escape"); await g.wait(350); await g.record("vide"); }
  if (await g.count(OPEN)) {
    await g.click(await g.at(OPEN)); await g.wait(350); await g.record("bouton"); await g.move(await g.at(HINT, 2)); await g.record("bouton, survol"); await g.click(await g.at(OPEN)); await g.wait(350); await g.record("bouton encore"); await g.click(await g.at(OPEN)); await g.wait(350); await g.key("ArrowDown"); await g.record("bouton, bas"); await g.click(await g.at(HINT, 1)); await g.wait(350); await g.record("bouton, choisi");
    if (await g.count(OPEN)) { await g.down(await g.at(OPEN)); await g.wait(500); await g.record("bouton tenu"); await g.move(await g.at(HINT, 0)); await g.wait(80); await g.up(); await g.wait(350); await g.record("relache sur un element"); }
    await g.focus(OPEN); await g.key("ArrowDown"); await g.wait(350); await g.record("bas sur le bouton");
  }
});
const guessTeams = guess("equipes", "8", async (g) => {
  await g.focus(GUESS); await g.key("ArrowDown"); await g.wait(800); await g.record("ouvert"); await g.key("ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown"); await g.wait(200); await g.record("sixieme"); await g.wheel(await g.at(HINT, 2), 0, 500); await g.wait(300); await g.record("molette"); await g.key("Escape"); await g.wait(300); await g.record("ferme");
  for (const text of ["design", "JOSE", "zz", "mar", "leé", " "]) { await retype(g, text); await g.wait(700); await g.record(`tape ${text}`); }
  await retype(g, "sales"); await g.wait(500); await g.key("ArrowDown", "ArrowDown", "Enter"); await g.wait(350); await g.record("entree"); await g.key("Backspace"); await g.wait(500); await g.record("une lettre en moins"); await g.click(await g.at(HINT, 0)); await g.wait(350); await g.record("clic"); await g.key("Ctrl+a", "Delete"); await g.wait(350); await g.record("vide");
});
const guessServer = guess("serveur", "9", async (g) => {
  const OPEN = slot("autocomplete-trigger"), CLEAR = slot("autocomplete-clear");
  await g.random(0.5); await g.focus(GUESS); await g.record("focus");
  await g.key("r"); await g.wait(150); await g.record("attente"); await g.wait(1000); await g.record("reponse"); await g.key("u", "s"); await g.wait(150); await g.record("rus, attente"); await g.wait(1000); await g.record("rus"); await g.key("ArrowDown", "Enter"); await g.wait(150); await g.record("choisi"); await g.wait(1000); await g.record("choisi, reponse");
  await retype(g, "error"); await g.wait(1200); await g.record("panne"); await retype(g, "qqq"); await g.wait(1200); await g.record("rien"); await retype(g, "python"); await g.wait(1200); await g.record("python"); await g.key("ArrowDown", "ArrowDown", "ArrowDown"); await g.record("troisieme");
  await g.click(await g.at(CLEAR)); await g.wait(400); await g.record("efface"); await g.key("a"); await g.wait(1200); await g.record("a"); await g.key("Backspace"); await g.wait(400); await g.record("a efface"); await g.click(await g.at(OPEN)); await g.wait(350); await g.record("bouton a vide"); await g.key("c", "a"); await g.wait(1200); await g.record("ca"); await g.click(FAR); await g.wait(350); await g.record("clic dehors");
  await g.random(0); await retype(g, "react"); await g.wait(800); await g.record("panne au hasard");
});
const guessForm = guess("formulaire", "12", async (g) => {
  const send = async (button, name) => { await g.click(await g.at(slot("button"), button)); await g.wait(400); await g.record(name); };
  await send(1, "refuse"); await g.click(await g.at(slot("field-label"))); await g.record("clic sur le libelle"); await g.key("f", "o"); await g.wait(300); await g.record("fo"); await g.key("Enter"); await g.wait(350); await g.record("entree, liste ouverte"); await g.key("Enter"); await g.wait(350); await g.record("entree, liste fermee");
  await retype(g, "fix"); await g.wait(300); await g.key("ArrowDown", "Enter"); await g.wait(350); await g.record("choisi"); await send(1, "envoye"); await g.wait(400); await send(1, "refuse encore"); await g.click(await g.at(GUESS)); await g.key("b"); await g.wait(300); await send(0, "annule");
});

// ------------------------------------------------------------------ filtres
const filtre = (name, only, play) => ({ name: `filtre-${name}`, on: (id) => new RegExp(`^c-filters-(${only})$`).test(id), play });
const cell = (name) => `[data-filter-cell=${name}]`;
const ROWS = slot("cascader-item");
const keysOneByOne = async (g, keys, shot = false) => { for (const [i, k] of keys.entries()) { await g.key(k); await g.wait(k === "Enter" || k === "Escape" ? 450 : 150); await g.record(`${i + 1}. ${k}`, { shot }); } };
/** Ajoute un filtre au clavier puis a la souris, et passe par le menu d'une puce. */
const filterAdd = filtre("ajout", "1|3", async (g) => {
  const chips = await g.count(slot("filter-chip")), last = async (selector) => (await g.count(selector)) - 1;
  const ADD = slot("filters") + " " + slot("button");
  await g.focus(ADD, 0); await g.key("Enter"); await g.wait(450); await g.record("champs");
  await keysOneByOne(g, ["ArrowDown", "Enter", "ArrowDown", "Enter", "ArrowDown", "Enter", "Escape"], true);
  await g.note("puces", (await g.count(slot("filter-chip"))) - chips);
  for (const [i, name] of [[1, "deuxieme ligne"], [2, "troisieme ligne"], [3, "quatrieme ligne"]]) {
    await g.open(); const menus = slot("filter-chip") + " " + slot("dropdown-menu-trigger");
    await g.click(await g.at(menus, 0)); await g.wait(400); await g.record(`menu, ${name}`);
    await g.click(await g.at("[role=menuitem]", i - 1)); await g.wait(500); await g.record(`menu, ${name}, choisie`);
  }
  await g.click(await g.at(slot("filter-chip") + " " + slot("popover-trigger"), await last(slot("filter-chip") + " " + slot("popover-trigger")))); await g.wait(450); await g.record("valeur");
  if (await g.count(ROWS)) { await g.click(await g.at(ROWS, 0)); await g.wait(300); await g.record("valeur, premiere"); }
  await g.click(FAR); await g.wait(450); await g.record("dehors");
});
/** Deplacement des lignes : le texte sous le constructeur dit ou la ligne s'est posee. */
const filterDrag = filtre("glisser", "11", async (g) => {
  const moves = [["premiere sous la derniere", 0, 3, 0.9], ["derniere en tete", 4, 0, 0.1], ["derniere dans le groupe", 4, 1, 0.9], ["hors du groupe", 1, 0, 0.1], ["groupe en tete", 3, 0, 0.1]];
  for (const [name, from, to, fy] of moves) {
    await g.open();
    const start = await g.at(cell("drag"), from), end = await g.at(cell("field"), to, 0.5, fy);
    await g.down(start); await g.slide([0, 3], 1); await g.record(`${name}, trois pixels`, { shot: false });
    await g.slide([end[0] - start[0], end[1] - start[1] - 3], 12, 30); await g.wait(150); await g.record(`${name}, en cours`);
    await g.up(); await g.wait(400); await g.record(`${name}, lachee`);
  }
  await g.open();
  const start = await g.at(cell("drag"), 4);
  await g.down(start); await g.slide([-40, -150], 8, 30); await g.wait(100); await g.record("avant echap"); await g.key("Escape"); await g.wait(200); await g.record("echap"); await g.up(); await g.wait(300); await g.record("lachee apres echap");
});
/** Meme chose au clavier, et le passage d'une cellule a l'autre. */
const filterKeys = filtre("clavier", "11", async (g) => {
  await g.focus(cell("field"), 0);
  await keysOneByOne(g, ["ArrowRight", "ArrowRight", "ArrowRight", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowUp", "ArrowLeft", "Home", "End", "Ctrl+Home", "Ctrl+End"]);
  for (const [at, keys] of [[0, ["Alt+ArrowDown", "Alt+ArrowDown", "Alt+ArrowDown", "Alt+ArrowUp"]], [4, ["Alt+ArrowUp", "Alt+ArrowUp"]], [3, ["Alt+ArrowUp", "Alt+ArrowDown", "Alt+ArrowDown"]]]) {
    await g.open(); await g.focus(cell("drag"), at);
    for (const [i, k] of keys.entries()) { await g.key(k); await g.wait(250); await g.record(`ligne ${at}, ${i + 1}. ${k}`); }
  }
});
/** Les menus de ligne et de groupe, le lien « et / ou », l'ajout et la saisie directe. */
const filterBuild = filtre("constructeur", "11", async (g) => {
  const press = async (selector, i, name) => { await g.click(await g.at(selector, i)); await g.wait(450); await g.record(name); };
  await press(cell("combinator"), 0, "lien de la racine"); await press(cell("combinator"), 1, "lien du groupe");
  await g.click(await g.at("input" + cell("value"), 0)); await g.wait(100); await g.record("saisie"); await g.key("s", "x"); await g.wait(150); await g.record("saisie, deux lettres"); await g.key("Enter"); await g.wait(200); await g.record("saisie, entree");
  await g.click(await g.at("input" + cell("value"), 1)); await g.key("Ctrl+a", "7", "5"); await g.wait(150); await g.key("Tab"); await g.wait(200); await g.record("nombre, tab");
  for (const [at, name] of [[0, "regle"], [3, "groupe"]]) {
    await g.open(); await press(cell("menu"), at, `menu ${name}`); const n = await g.count("[role=menuitem]");
    for (let i = 0; i < n; i++) { await g.open(); await g.click(await g.at(cell("menu"), at)); await g.wait(400); await press("[role=menuitem]", i, `menu ${name}, ligne ${i + 1}`); }
  }
  await g.open(); await press(cell("add"), 0, "ajout au groupe"); await g.key("Escape"); await g.wait(400);
  const foot = slot("filters-advanced-footer") + " button", n = await g.count(foot);
  for (let i = 0; i < n; i++) { await g.open(); await press(foot, i, `pied, bouton ${i + 1}`); }
  await g.open(); await g.click(await g.at(foot, 0)); await g.wait(450); await keysOneByOne(g, ["Enter", "ArrowDown", "Enter", "a", "Escape"], true);
});
/** Le constructeur dans son panneau, au-dessus du tableau. */
const filterPanel = filtre("panneau", "10", async (g) => {
  const OPEN = slot("card-action") + " " + slot("popover-trigger");
  await g.click(await g.at(OPEN)); await g.wait(500); await g.record("panneau");
  await g.click(await g.at(cell("combinator"), 1)); await g.wait(300); await g.record("lien du groupe");
  await g.click(await g.at(cell("value"), 0)); await g.wait(450); await g.record("valeur des etapes"); await g.click(await g.at(ROWS, 0)); await g.wait(300); await g.record("une etape de plus"); await g.key("Escape"); await g.wait(400); await g.record("echap"); await g.key("Escape"); await g.wait(450); await g.record("echap, panneau");
  await g.click(await g.at(slot("card-action") + " > button", 1)); await g.wait(300); await g.record("remis");
});

// ------------------------------------------------------------------ signature
const INK = slot("signature-pad-area"), sign = (name, only, play) => ({ name: `signature-${name}`, on: (id) => new RegExp(`^c-signature-pad-(${only})$`).test(id), play });
const padReady = async (g) => { await g.stamps(); await g.clock("2026-03-05T16:38:47"); await g.downloads(); if (g.id.endsWith("-8")) { await g.click(await g.at(slot("item-actions") + " button")); await g.wait(450); } };
/** Trace une ligne brisee, en fractions de la zone. */
const trace = async (g, points, i = 0, n = 6) => {
  let last = await g.at(INK, i, ...points[0]); await g.down(last);
  for (const p of points.slice(1)) { const next = await g.at(INK, i, ...p); await g.slide([next[0] - last[0], next[1] - last[1]], n); last = next; }
};
const LOOPS = [[0.2, 0.6], [0.3, 0.2], [0.36, 0.8], [0.45, 0.3], [0.5, 0.65], [0.42, 0.6], [0.7, 0.45]], DASH = [[0.25, 0.75], [0.75, 0.7]], HOOK = [[0.6, 0.3], [0.7, 0.32], [0.61, 0.34]];
/** Le dessin a la souris, les raccourcis, puis chaque bouton. */
const signMouse = sign("souris", "\\d+", async (g) => {
  await padReady(g); await g.record("depart");
  const pads = Math.min(await g.count(INK), 2);
  for (let i = 0; i < pads; i++) {
    await trace(g, LOOPS, i); await g.wait(60); await g.record(`trait ${i}, en cours`); await g.up(); await g.wait(80); await g.record(`trait ${i}`);
    await g.click(await g.at(INK, i, 0.15, 0.3)); await g.wait(80); await g.record(`point ${i}`);
    await trace(g, HOOK, i, 4); await g.slide([900, 300], 3); await g.up(); await g.wait(80); await g.record(`retour et sortie ${i}`);
    for (const k of ["Ctrl+z", "Ctrl+z", "Ctrl+Shift+z", "Ctrl+y", "Ctrl+z"]) { await g.key(k); await g.wait(60); await g.record(`${k} ${i}`); }
    await trace(g, DASH, i); await g.up(); await g.key("Ctrl+y"); await g.wait(60); await g.record(`barre ${i}`);
  }
  await g.down(await g.at(INK, 0, 0.5, 0.5), { button: "right", buttons: 2 }); await g.up({ button: "right" }); await g.wait(60); await g.record("clic droit"); await g.key("Escape");
  for (const part of ["undo", "undo", "undo", "undo", "undo", "redo", "redo", "clear", "undo", "save"]) {
    const b = slot(`signature-pad-${part}`);
    if ((await g.count(b)) && (await g.read(b, 0, "disabled")) === null) { await g.click(await g.at(b)); await g.wait(120); await g.record(`bouton ${part}`); }
  }
  await g.focus(INK); await g.key("Tab"); await g.record("tab"); await g.key("Shift+Tab"); await g.record("maj tab");
});
/** Stylet, doigt, main posee et geste repris par le systeme. */
const signPen = sign("stylet", "2|9|10", async (g) => {
  await padReady(g);
  const line = async (kind, options, end = "pointerup") => {
    const pen = (type, fx, fy, pressure) => g.pointer(type, INK, 0, fx, fy, { pointerType: kind, pressure, ...options });
    await pen("pointerdown", 0.2, 0.5, 0.1); for (let k = 1; k <= 8; k++) await pen("pointermove", 0.2 + k * 0.06, 0.5 + Math.sin(k) * 0.25, k / 8);
    await g.wait(50); await g.record(`${kind}, en cours`); await pen(end, 0.69, 0.6, 0); await g.wait(80); await g.record(`${kind}, ${end}`);
  };
  for (const kind of ["pen", "touch", "mouse"]) { await line(kind, {}); await line(kind, {}, "pointercancel"); await line(kind, { isPrimary: false }); }
  const at = (type, kind, id, x) => g.pointer(type, INK, 0, x, 0.4, { pointerType: kind, pointerId: id, pressure: 0.6 });
  await at("pointerdown", "touch", 5, 0.2); await at("pointermove", "touch", 5, 0.3); g.note("menu retenu", await g.pointer("contextmenu", INK, 0, 0.3, 0.4, {}));
  await at("pointerdown", "pen", 6, 0.5); await at("pointermove", "touch", 5, 0.4); await at("pointermove", "pen", 6, 0.7); await at("pointerdown", "touch", 7, 0.1); await at("pointerup", "touch", 5, 0.4); await g.wait(60); await g.record("paume puis stylet"); await at("pointerup", "pen", 6, 0.7); await g.wait(80); await g.record("stylet leve");
  g.note("menu laisse", await g.pointer("contextmenu", INK, 0, 0.3, 0.4, {}));
  if (g.id.endsWith("-9")) { await g.click(await g.at(slot("switch"))); await g.wait(300); await g.record("stylet seul"); for (const kind of ["touch", "mouse", "pen"]) await line(kind, {}); }
});
/** Ce que chaque exemple fait de la signature. */
const signUse = sign("usage", "\\d+", async (g) => {
  await padReady(g);
  const n = Number(g.id.split("-").at(-1)), draw = async (i = 0) => { await trace(g, LOOPS, i); await g.up(); await g.wait(80); };
  const press = async (selector, i, name, ms = 200) => { await g.click(await g.at(selector, i)); await g.wait(ms); await g.record(name); };
  const B = slot("button"), FOOT = slot("card-footer") + " button", TOP = slot("card-action") + " button";
  if (n === 1) { await draw(); await press(slot("signature-pad-save"), 0, "enregistre"); await draw(); await press(slot("signature-pad-save"), 0, "enregistre encore"); }
  if (n === 3) {
    const form = `form ${B}`;
    await press(form, 0, "envoi vide"); await g.down(await g.at(INK)); await g.wait(80); await g.record("le trait efface l'erreur"); await g.up(); await draw(); await press(form, 0, "envoi"); await g.click(await g.at(slot("input"))); await g.key("A", "d", "a"); await press(form, 0, "envoi avec un nom");
    await press(form, 1, "reinitialise"); await g.focus(INK); await g.key("Ctrl+z"); await g.wait(80); await g.record("annule la reinitialisation"); await g.focus("input[name=signature]"); await g.record("focus rendu a la zone");
  }
  if (n === 4) {
    const MENU = slot("dropdown-menu-trigger"), ROW = "[role=menuitemradio]", FILE = "[role=menuitem]";
    await draw();
    for (const [menu, row] of [[0, 1], [1, 2], [0, 2], [1, 0]]) { await g.click(await g.at(MENU, menu)); await g.wait(350); await g.record(`menu ${menu}`); await press(ROW, row, `menu ${menu}, choix ${row}`, 350); await trace(g, menu ? DASH : HOOK); await g.up(); await g.wait(80); await g.record(`menu ${menu}, trait`); }
    for (const row of [0, 1]) { await g.click(await g.at(MENU, 2)); await g.wait(350); await g.record("menu telecharger"); await press(FILE, row, `fichier ${row}`, 350); g.note(`fichier ${row}`, await g.downloaded()); }
    await g.click(await g.at("[aria-label='Replay signature']")); await g.wait(2500); await g.record("rejoue, fini");
    await press(FOOT, 0, "signe"); await draw(); await g.record("verrouille"); await press(TOP, 0, "modifie"); await draw(); await g.record("rouvert");
  }
  if (n === 5) { await draw(); for (let i = 0; i < 4; i++) await press(slot("signature-pad-save"), i, `format ${i + 1}`, 250); await draw(); await g.record("un trait efface le resultat"); }
  if (n === 6) {
    await draw(); await press(B, 0, "adopte"); await press("[role=tab]", 1, "onglet texte", 300); await g.click(await g.at(slot("input"))); await g.key(" ", "M"); await g.record("une lettre"); await g.key("a", "y", "a", " "); await g.record("un nom"); await press(B, 0, "adopte le nom"); await press("[role=tab]", 0, "onglet dessin", 300);
  }
  if (n === 7) { await draw(); await press(slot("checkbox"), 0, "accepte"); await press(FOOT, 0, "signe"); await draw(); await g.record("verrouille"); await press(TOP, 0, "recommence", 250); }
  if (n === 8) {
    const DOOR = slot("dialog-footer") + " button", EDIT = slot("item-actions") + " button";
    await draw(); await press(DOOR, 1, "enregistre", 450); await press(EDIT, 0, "modifie", 450); await draw(); await press(DOOR, 0, "abandonne", 450); await press(slot("item-footer") + " button", 0, "retire", 250);
  }
  if (n === 10) { for (let i = 0; i < 4; i++) await draw(i); await g.record("tout paraphe"); await press(slot("signature-pad-clear"), 1, "efface un"); await draw(1); await press("[data-slot=button].self-end", 0, "envoie"); }
  if (n === 11) { await g.click(await g.at(slot("input"))); await g.key("A", "d", "a", " "); await draw(); await g.record("pret"); await press(FOOT, 0, "livre"); await draw(); await g.record("verrouille"); }
  if (n === 12) { await draw(); await press(B, 0, "joint", 500); await press(B, 1, "efface"); }
});

// ------------------------------------------------------------------ carrousel
const REEL = slot("carousel-content"), BEFORE = slot("carousel-previous"), AFTER = slot("carousel-next"), SLIDE = slot("carousel-item");
/** Le temps qu'un defilement s'acheve. Le mouvement lui-meme est compare image par image par carousel-motion.mjs. */
const GLIDE = 2000;
const reel = (name, only, play) => ({ name: `carousel-${name}`, on: (id) => new RegExp(`^c-carousel-(${only})$`).test(id), play });
/** Les boutons debordent de l'exemple : il faut leur faire une place a l'ecran. */
const reelReady = async (g) => { await g.poke("document.body.style.padding = '80px'"); await g.wait(400); };
/** Glisse dans une zone, de `[dx, dy]` pixels ; `speed`, en pixels par milliseconde, donne l'elan. */
const fling = async (g, i, from, by, { hold = false, n = 8, record } = {}) => {
  await g.down(await g.at(REEL, i, ...from)); await g.slide(by, n, 24);
  if (hold) { await g.wait(GLIDE); if (record) await g.record(`${record}, tenu`); }
  await g.up(); await g.wait(GLIDE); if (record) await g.record(record);
};
/** Boutons, fleches, points et miniatures. */
const reelButtons = reel("boutons", "\\d+", async (g) => {
  await reelReady(g); await g.record("depart");
  if (g.id.endsWith("-5")) return;
  const enabled = async (b) => (await g.count(b)) && (await g.read(b, 0, "disabled")) === null;
  for (const [b, name] of [[AFTER, "suivant"], [BEFORE, "precedent"]]) for (let i = 0; i < 5 && (await enabled(b)); i++) { await g.click(await g.at(b)); await g.wait(GLIDE); await g.record(`${name} ${i}`); }
  if (await g.count(AFTER)) {
    for (let i = 0; i < 3; i++) await g.click(await g.at(AFTER));
    await g.wait(GLIDE); await g.record("trois clics de suite");
    for (const k of ["ArrowLeft", "ArrowRight", "ArrowRight", "ArrowUp", "Tab", "ArrowLeft"]) { await g.key(k); await g.wait(GLIDE); await g.record(`touche ${k}`); }
  }
  const DOT = "[aria-label^='Go to slide']", THUMB = "[data-slot=carousel]:not(:first-child) [data-slot=carousel-item], .absolute [data-slot=carousel-item]";
  for (const i of [3, 4, 0, 2]) if (await g.count(DOT)) { await g.click(await g.at(DOT, i)); await g.wait(GLIDE); await g.record(`point ${i}`); }
  for (const i of [3, 5, 4, 7, 9, 2, 0]) if ((await g.count(THUMB)) > i) {
    const [x, y] = await g.at(THUMB, i), [left, , w] = [(await g.at(REEL, 1, 0))[0], 0, (await g.at(REEL, 1, 1))[0]];
    if (x > left && x < w) { await g.click([x, y]); await g.wait(GLIDE); await g.record(`miniature ${i}`); }
  }
});
/** Glisser a la souris : lent, vif, au-dela des bouts, en travers, au bouton droit. */
const reelDrag = reel("souris", "1|2|6|9", async (g) => {
  const tall = g.id.endsWith("-2"), by = (n) => (tall ? [0, n] : [n, 0]), zones = await g.count(REEL);
  for (let i = 0; i < zones; i++) {
    await reelReady(g); await g.pace(0.08); await fling(g, i, [0.6, 0.6], by(-40), { record: `petit ${i}`, hold: true });
    await fling(g, i, [0.8, 0.8], by(-200), { record: `lent ${i}`, hold: true });
    await g.open(); await reelReady(g); await g.pace(1.2);
    await fling(g, i, [0.8, 0.8], by(-60), { record: `vif ${i}` }); await fling(g, i, [0.8, 0.8], by(-90), { record: `vif encore ${i}` });
    await fling(g, i, [0.3, 0.3], by(70), { record: `retour ${i}` });
    await fling(g, i, [0.2, 0.2], by(180), { record: `au-dela du debut ${i}` });
    for (let k = 0; k < 6; k++) await fling(g, i, [0.9, 0.9], by(-160));
    await g.record(`vers la fin ${i}`); await fling(g, i, [0.8, 0.8], by(-150), { record: `au-dela de la fin ${i}` });
    await fling(g, i, [0.5, 0.5], by(40).reverse(), { record: `en travers ${i}` });
    await g.down(await g.at(REEL, i, 0.5, 0.5), { button: "right", buttons: 2 }); await g.up({ button: "right" }); await g.key("Escape"); await g.wait(GLIDE); await g.record(`clic droit ${i}`);
    await fling(g, i, [0.5, 0.5], by(0), { record: `clic ${i}` });
    // Un geste interrompt le defilement en cours.
    await g.down(await g.at(REEL, i, 0.3, 0.3)); await g.slide(by(90), 6, 24); await g.up(); await g.wait(120); await fling(g, i, [0.5, 0.5], by(-10)); await g.record(`repris ${i}`);
  }
});
/** Doigt : defilement, geste en travers laisse a la page. */
const reelTouch = reel("doigt", "1|2|6|9", async (g) => {
  const tall = g.id.endsWith("-2"), by = (n) => (tall ? [0, n] : [n, 0]);
  await reelReady(g); await g.pace(0.8);
  for (const [name, at, move] of [["avance", 0.8, by(-110)], ["avance encore", 0.8, by(-110)], ["recule", 0.2, by(110)], ["en travers", 0.5, by(90).reverse()], ["petit", 0.5, by(-14)]]) {
    await g.touch(await g.at(REEL, 0, at, at)); await g.slide(move, 8, 24); await g.lift(); await g.wait(GLIDE); await g.record(name);
  }
});
/** Defilement automatique : le temps qui passe, un bouton, puis un geste qui l'arrete. */
const reelAutoplay = reel("automatique", "5", async (g) => {
  await g.wait(1200); await g.record("avant le premier delai"); await g.wait(2100); await g.record("une diapositive plus loin");
  await g.open(); await g.wait(11200); await g.record("apres la derniere, la premiere");
  await g.open(); await g.pace(0.8); await fling(g, 0, [0.8, 0.5], [-60, 0]); await g.record("geste"); await g.wait(3000); await g.record("toujours arrete");
  await g.click(await g.at(AFTER)); await g.wait(GLIDE); await g.record("bouton"); await g.wait(2500); await g.record("reste arrete");
  await g.open(); await g.wait(300); await g.click(await g.at(AFTER)); await g.wait(1300); await g.record("le bouton ne l'arrete pas"); await g.wait(2000); await g.record("il continue");
});
/** Mesures refaites : taille, diapositives ajoutees et retirees, focus au clavier. */
const reelChanges = reel("mesures", "1|2|3|6|9|11", async (g) => {
  const tall = g.id.endsWith("-2"), BAND = `document.querySelector('${REEL} > div')`;
  await g.poke(`document.querySelectorAll("${SLIDE}").forEach((el) => (el.tabIndex = 0))`); await reelReady(g);
  for (const k of ["Tab", "Tab", "Tab", "Shift+Tab", "Tab", "Tab", "Tab"]) { await g.key(k); await g.wait(400); await g.record(`focus ${k}`); }
  await g.poke(`document.querySelector("${slot("carousel")}").style.cssText = "${tall ? "max-width:200px" : "max-width:260px"}"`); await g.wait(500); await g.record("plus etroit");
  if (tall) { await g.poke(`${BAND}.style.height = "240px"`); await g.wait(500); await g.record("moins haut"); }
  await g.poke(`for (let i = 0; i < 2; i++) ${BAND}.append(${BAND}.lastElementChild.cloneNode(true))`); await g.wait(500); await g.record("deux de plus");
  for (let i = 0; i < 2; i++) if ((await g.count(AFTER)) && (await g.read(AFTER, 0, "disabled")) === null) { await g.click(await g.at(AFTER)); await g.wait(GLIDE); await g.record(`suivant ${i}`); }
  await g.poke(`for (let i = 0; i < 2; i++) ${BAND}.lastElementChild.remove()`); await g.wait(500); await g.record("deux de moins");
  await g.poke(`document.querySelector("${slot("carousel")}").style.display = "none"`); await g.wait(300); await g.poke(`document.querySelector("${slot("carousel")}").style.display = ""`); await g.wait(GLIDE + 800); await g.record("cache puis montre");
  await g.pace(1); await fling(g, 0, [0.7, 0.7], tall ? [0, -60] : [-60, 0]); await g.record("geste ensuite");
});

// ------------------------------------------------------------------ envoi de fichiers
const PICTURES = [["paysage.png", "image/png", 3000], ["portrait.jpg", "image/jpeg", 1500000]], KINDS = [["contrat.pdf", "application/pdf", 52431], ["lettre.docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", 1024], ["budget.xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", 999], ["archive.zip", "application/zip", 1048576], ["film.mp4", "video/mp4", 7340032], ["son.mp3", "audio/mpeg", 20480], ["notes.txt", "text/plain", 0], ["sans-extension", "", 12]];
const HEAVY = [["enorme.png", "image/png", 53 * 1048576], ["petit.png", "image/png", 10]], MANY = Array.from({ length: 12 }, (_, i) => [`serie-${i + 1}.png`, "image/png", 1000 + i]);
/** Fichiers fabriques, apercus sans adresse aleatoire, horloge qui ne rend jamais deux fois la meme heure (elle sert d'identifiant), selecteur du navigateur remplace par une reponse immediate, journal des textes affiches. */
const UPLOAD = `
  window.made = (list) => { const data = new DataTransfer(); for (const [name, type, size] of list) data.items.add(new File([new Uint8Array(size)], name, { type, lastModified: 1700000000000 })); return data; };
  URL.createObjectURL = (file) => "data:image/svg+xml," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30" fill="hsl(' + ((file.name.length * 37 + file.size) % 360) + ' 60% 60%)"/></svg>');
  URL.revokeObjectURL = () => {};
  const now = Date.now; let last = 0; Date.now = () => (last = Math.max(last + 1, now()));
  window.asked = []; window.answer = [];
  HTMLInputElement.prototype.click = function () { asked.push([this.type, this.accept, this.multiple]); if (!answer.length) return; this.files = made(answer).files; this.dispatchEvent(new Event("change", { bubbles: true })); };
  window.field = () => document.querySelector("input[type=file]") ?? [...document.querySelectorAll("button")].find((b) => /select|browse|choose|add/i.test(b.textContent));
  window.over = (type, list, at = field(), extra = {}) => { const ev = new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: made(list), ...extra }); at.dispatchEvent(ev); (window.kept ??= []).push(type + ":" + ev.defaultPrevented); };
  window.give = (list) => { const at = field(); if (at.matches("input")) { at.files = made(list).files; at.dispatchEvent(new Event("change", { bubbles: true })); } else { answer = list; at.click(); answer = []; } };
  window.told = [document.body.innerText.replace(/\\s+/g, " ")]; let due = false; const look = () => { due = false; const text = document.body.innerText.replace(/\\s+/g, " "); if (told.at(-1) !== text) told.push(text); }; new MutationObserver(() => { if (!due) { due = true; requestAnimationFrame(look); } }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
  window.tell = () => { document.body.dataset.told = JSON.stringify([asked, window.kept ?? [], told]); };`;
const uploads = (name, only, play, more = {}) => ({ name: `envoi-${name}`, on: (id) => new RegExp(`^c-file-upload-(${only})$`).test(id) || (id === "c-attachment-6" && /^(choix|boutons)$/.test(name)), play, ...more });
/** Duree d'un envoi simule, au hasard fige. */
const sent = (g) => ({ 5: 4800, 6: 4800, 7: 1800, 8: 1800, 9: 4300, 10: 2800 })[g.id.match(/\d+$/)[0]] ?? 300;
const uploadReady = async (g, chance = 0.5) => { await g.open(); await g.random(chance); await g.poke(UPLOAD); };
const told = async (g, name) => { await g.poke("tell()"); g.note(name, await g.read("body", 0, "data-told")); await g.poke("delete document.body.dataset.told"); };
/** Choisir : une image, d'autres genres, trop lourd, trop nombreux, deux fois le meme, rien. */
const uploadPick = uploads("choix", "\\d+", async (g) => {
  for (const [name, ...lists] of [["images", PICTURES], ["une image", PICTURES.slice(0, 1)], ["genres", KINDS], ["genres un par un", ...KINDS.map((k) => [k])], ["trop lourd", HEAVY], ["trop nombreux", MANY], ["doublon", PICTURES, PICTURES], ["erreur puis bon", HEAVY.slice(0, 1), PICTURES], ["rien", []]]) {
    await uploadReady(g); for (const list of lists) { await g.poke(`give(${JSON.stringify(list)})`); await g.wait(60); }
    await g.wait(sent(g)); await g.record(name); await told(g, `${name} : textes`);
  }
});
/** Deposer : entree, passage sur un enfant, sortie, depot. */
const uploadDrop = uploads("depot", "\\d+", async (g) => {
  const list = JSON.stringify(PICTURES); await uploadReady(g); await g.wait(sent(g));
  await g.poke(`over("dragenter", ${list})`); await g.wait(400); await g.record("entree");
  await g.poke(`over("dragover", ${list})`); await g.wait(300); await g.record("survol");
  await g.poke(`over("dragleave", ${list}, field(), { relatedTarget: field().parentElement.querySelector("button") ?? field() })`); await g.wait(400); await g.record("vers un enfant");
  await g.poke(`over("dragleave", ${list}, field(), { relatedTarget: document.body })`); await g.wait(400); await g.record("sortie");
  await g.poke(`over("dragenter", ${list})`); await g.poke(`over("drop", ${list})`); await g.wait(sent(g)); await g.record("depot");
  await g.poke(`over("dragenter", [])`); await g.poke(`over("drop", [])`); await g.wait(1500); await g.record("depot vide"); await told(g, "textes");
});
/** Chaque bouton, l'un apres l'autre, sur une liste pleine ; les images arrivent quand `load` est simule. */
const uploadButtons = uploads("boutons", "\\d+", async (g) => {
  const full = async (chance) => { await uploadReady(g, chance); await g.poke(`give(${JSON.stringify(g.id.endsWith("-9") || /-[56]$/.test(g.id) ? [...PICTURES, ...KINDS.slice(0, 1)] : PICTURES)})`); await g.wait(sent(g)); };
  await full(); await g.record("plein"); const n = await g.count("button");
  for (let i = 0; i < n; i++) {
    await full(); await g.poke(`answer = ${JSON.stringify([["ajout.png", "image/png", 4000]])}; document.querySelectorAll("button")[${i}].click()`); await g.wait(sent(g)); await g.record(`bouton ${i}`);
    if (await g.count(slot("dialog-content"))) { await g.key("Escape"); await g.wait(400); await g.record(`bouton ${i}, Echap`); }
    await told(g, `bouton ${i} : textes`);
  }
  await full(); for (let i = 0; i < 12 && (await g.count("button")); i++) await g.key("Tab"); await g.record("Tab");
  await full(); await g.poke(`document.querySelectorAll("img").forEach((el) => el.dispatchEvent(new Event("load")))`); await g.wait(600); await g.record("images chargees");
  await g.poke(`document.querySelectorAll("img").forEach((el) => el.dispatchEvent(new Event("error")))`); await g.wait(600); await g.record("images en erreur");
  const r = await g.count("img"); for (let i = 0; i < Math.min(r, 3); i++) { await g.move(await g.at("img", i)); await g.wait(500); await g.record(`survol ${i}`); }
});
/** Envois qui echouent (hasard a 0,05), puis nouvel essai. */
const uploadFail = uploads("echec", "5|6|9|10", async (g) => {
  await uploadReady(g, 0.05); await g.poke(`give(${JSON.stringify([...PICTURES, ...KINDS.slice(0, 2)])})`); await g.wait(13000); await g.record("echec"); await told(g, "echec : textes");
  const n = await g.count("button"); await g.random(0.5);
  for (let i = 0; i < n; i++) if ((await g.count("button")) > i) { await g.move(await g.at("button", i)); await g.wait(700); await g.record(`survol bouton ${i}`); }
  await g.poke(`[...document.querySelectorAll("button")].filter((b) => /retry/i.test(b.textContent + b.ariaLabel) || b.querySelector("[class*=refresh], [class*=rotate]")).forEach((b) => b.click())`); await g.wait(7000); await g.record("nouvel essai"); await told(g, "nouvel essai : textes");
});
const HOLD = slot("sortable-item-handle");
/** Ranger les images : souris, clavier, doigt, abandon, et l'avis affiche au depot. */
const uploadSort = uploads("rangement", "8", async (g) => {
  for (const [name, from, by] of [["0 vers 2", 0, [370, 10]], ["4 vers 0", 4, [-730, 0]], ["1 vers 0", 1, [-150, 5]], ["loin", 2, [60, 500]], ["sur place", 1, [20, 0]], ["trop court", 1, [6, 4]]]) {
    await uploadReady(g); await g.move(await g.at(HOLD, from)); await g.wait(300); await g.down(); await g.wait(60); await g.record(`${name} : appui`);
    await g.slide(by, 10, 20); await g.wait(500); await g.record(`${name} : tire`); await g.up(); await g.wait(900); await g.record(`${name} : pose`);
    await g.wait(3600); await g.record(`${name} : avis parti`);
  }
  await uploadReady(g); await g.down(await g.at(HOLD, 0)); await g.slide([370, 0], 10, 20); await g.wait(400); await g.key("Escape"); await g.wait(600); await g.record("abandon"); await g.up(); await g.wait(400); await g.record("abandon, relache");
  for (const keys of [["ArrowRight", "ArrowRight", "ArrowLeft"], ["ArrowDown", "ArrowUp"], ["ArrowLeft"]]) {
    await uploadReady(g); await g.focus(`${HOLD} button`, 1); await g.key(" "); await g.wait(400); await g.record(`clavier ${keys} : prise`);
    for (const [i, k] of keys.entries()) { await g.key(k); await g.wait(700); await g.record(`clavier ${keys} : ${i}`); }
    await g.key(" "); await g.wait(900); await g.record(`clavier ${keys} : pose`);
  }
  await uploadReady(g); await g.focus(`${HOLD} button`, 1); await g.key(" "); await g.key("ArrowRight"); await g.wait(500); await g.key("Escape"); await g.wait(600); await g.record("clavier : abandon");
  await uploadReady(g); await g.touch(await g.at(HOLD, 0)); await g.wait(400); await g.slide([190, 0], 8, 20); await g.wait(400); await g.record("doigt"); await g.lift(); await g.wait(900); await g.record("doigt leve");
  await uploadReady(g); await g.touch(await g.at(HOLD, 0)); await g.slide([190, 0], 8, 10); await g.wait(400); await g.record("doigt vif"); await g.lift(); await g.wait(500); await g.record("doigt vif leve");
}, { toasts: true });

// ------------------------------------------------------------------ listes triables
const sorts = (name, only, play) => ({ name: `tri-${name}`, toasts: true, on: (id) => new RegExp(`^c-sortable-(${only})$`).test(id), play });
/** Ecart entre deux poignees : le geste vise la place d'un autre element, quelle que soit la liste. */
const apart = async (g, from, to) => { const [a, b] = [await g.at(HOLD, from), await g.at(HOLD, to)]; return [b[0] - a[0], b[1] - a[1]]; };
const carry = async (g, from, by, name, { settled = 900 } = {}) => {
  await g.move(await g.at(HOLD, from)); await g.wait(300); await g.down(); await g.slide(by, 10, 20); await g.wait(500); await g.record(`${name} : tire`);
  await g.up(); await g.wait(settled); await g.record(`${name} : pose`);
};
const sortMouse = sorts("souris", "\\d", async (g) => {
  const last = (await g.count(HOLD)) - 1;
  for (const [from, to, k] of [[0, 2, 1], [0, last, 1.02], [last, 0, 1], [1, 2, 0.45], [2, 1, 0.7], [1, 0, 3], [3, 4, 1.4]]) { await g.open(); await g.random(0.9); const [x, y] = await apart(g, from, to); await carry(g, from, [x * k + 4, y * k], `${from} vers ${to} x${k}`); }
  await g.open(); await g.random(0.9); for (const [from, to] of [[0, 1], [1, 3], [2, 0]]) { await carry(g, from, await apart(g, from, to), `a la suite ${from} ${to}`); }
  await g.open(); const by = await apart(g, 0, 2); await g.down(await g.at(HOLD, 0)); await g.slide(by, 10, 20); await g.wait(400); await g.key("Escape"); await g.wait(600); await g.record("abandon"); await g.up(); await g.wait(300); await g.record("abandon, relache");
  await g.open(); await carry(g, 1, [6, 5], "trop court"); await carry(g, 1, [0, 700], "loin dessous"); await carry(g, 1, [700, 0], "loin a cote");
});
const sortKeys = sorts("clavier", "\\d", async (g) => {
  const n = await g.count(slot("sortable-item"));
  for (const [i, ...keys] of [[0, "ArrowDown", "ArrowDown", "ArrowUp"], [n - 1, "ArrowUp", "ArrowUp"], [1, "ArrowRight", "ArrowLeft", "ArrowUp", "ArrowUp"]]) {
    await g.open(); await g.random(0.9); await g.poke(`document.querySelectorAll("${HOLD}")[${i}].tabIndex = 0`); await g.focus(HOLD, i); await g.key(" "); await g.wait(400); await g.record(`${i} : prise`);
    for (const [at, k] of keys.entries()) { await g.key(k); await g.wait(700); await g.record(`${i} : ${k} ${at}`); }
    await g.key(at(i) ? "Enter" : " "); await g.wait(900); await g.record(`${i} : pose`);
  }
  await g.open(); await g.poke(`document.querySelector("${HOLD}").tabIndex = 0`); await g.focus(HOLD, 0); await g.key("Enter"); await g.key("ArrowDown"); await g.wait(600); await g.key("Escape"); await g.wait(600); await g.record("abandon");
  await g.open(); for (let i = 0; i < 5; i++) await g.key("Tab"); await g.record("Tab");
  function at(i) { return i > 0; }
});
const sortTouch = sorts("doigt", "\\d", async (g) => {
  const by = await apart(g, 0, 1); await g.touch(await g.at(HOLD, 0)); await g.wait(400); await g.slide(by, 8, 20); await g.wait(500); await g.record("doigt"); await g.lift(); await g.wait(900); await g.record("doigt leve");
  await g.open(); await g.touch(await g.at(HOLD, 0)); await g.slide(by, 8, 10); await g.wait(400); await g.record("doigt vif"); await g.lift(); await g.wait(500); await g.record("doigt vif leve");
});
/** Enregistrement simule : reussi, refuse puis remis en ordre, et un second geste pendant l'attente. */
const sortSave = sorts("enregistrement", "8", async (g) => {
  for (const chance of [0.9, 0.1]) {
    await g.open(); await g.random(chance); await carry(g, 0, await apart(g, 0, 2), `hasard ${chance}`, { settled: 350 }); await g.wait(900); await g.record(`hasard ${chance} : reponse`); await g.wait(5500); await g.record(`hasard ${chance} : fini`);
    await g.open(); await g.random(chance); await carry(g, 0, await apart(g, 0, 1), `hasard ${chance}, deux gestes`, { settled: 100 }); await carry(g, 4, await apart(g, 4, 1), `hasard ${chance}, second`, { settled: 350 }); await g.wait(1200); await g.record(`hasard ${chance}, deux reponses`);
  }
});
/** Interrupteurs de l'exemple 5, avant et apres un tri. */
const sortSwitch = sorts("interrupteur", "5", async (g) => {
  const T = slot("switch"); await g.click(await g.at(T, 2)); await g.wait(300); await g.record("troisieme"); await carry(g, 2, await apart(g, 2, 0), "range"); await g.click(await g.at(T, 0)); await g.wait(300); await g.record("premier"); await g.click(await g.at(T, 4)); await g.wait(300); await g.record("dernier");
});

// ------------------------------------------------------------------ tableaux kanban
const boards = (name, only, play) => ({ name: `kanban-${name}`, toasts: true, on: (id) => new RegExp(`^c-kanban-(${only})$`).test(id), play });
const CARD = slot("kanban-item"), LANE = slot("kanban-column"), LIST = slot("kanban-column-content"), LANE_GRIP = slot("kanban-column-handle");
/** Trajet d'une carte (0 = premiere) jusqu'au point d'un autre element. */
const toward = async (g, from, selector, i, fx = 0.5, fy = 0.5) => { const a = await g.at(CARD, from), b = await g.at(selector, i, fx, fy); return [b[0] - a[0], b[1] - a[1]]; };
const haul = async (g, start, by, name, { settled = 900, steps = 12 } = {}) => {
  await g.move(start); await g.wait(300); await g.down(); await g.slide(by, steps, 20); await g.wait(600); await g.record(`${name} : tire`);
  await g.up(); await g.wait(settled); await g.record(`${name} : pose`);
};
const boardMouse = boards("souris", "\\d", async (g) => {
  const last = (await g.count(CARD)) - 1;
  for (const [from, to, fy] of [[0, 1, 0.6], [0, last, 0.4], [last, 0, 0.3], [1, last, 0.9], [2, 1, 0.5]]) { await g.open(); await g.random(0.9); await haul(g, await g.at(CARD, from), await toward(g, from, CARD, to, 0.5, fy), `carte ${from} sur ${to}`); }
  for (const [from, lane, fy] of [[0, 1, 0.97], [0, 2, 0.97], [last, 1, 0.02]]) { await g.open(); await g.random(0.9); await haul(g, await g.at(CARD, from), await toward(g, from, LIST, lane, 0.5, fy), `carte ${from} bas de colonne ${lane}`); }
  await g.open(); await g.random(0.9); await haul(g, await g.at(CARD, 0), await toward(g, 0, LANE, 1, -0.02, 0.5), "entre deux colonnes"); 
  await g.open(); await g.random(0.9); await haul(g, await g.at(CARD, 0), [6, 5], "trop court"); await haul(g, await g.at(CARD, 1), [0, 800], "loin dessous");
});
/** Aller, retour, plusieurs colonnes d'un seul geste, puis abandon en route. */
const boardTour = boards("trajet", "\\d", async (g) => {
  await g.open(); await g.random(0.9); const a = await toward(g, 0, LIST, 1, 0.5, 0.4), b = await toward(g, 0, LIST, 2, 0.5, 0.4);
  await g.down(await g.at(CARD, 0)); await g.slide(a, 12, 20); await g.wait(600); await g.record("deuxieme colonne"); await g.slide([b[0] - a[0], b[1] - a[1]], 12, 20); await g.wait(600); await g.record("troisieme colonne");
  await g.slide([-b[0], -b[1]], 16, 20); await g.wait(600); await g.record("retour"); await g.up(); await g.wait(900); await g.record("retour pose");
  await g.open(); await g.random(0.9); await g.down(await g.at(CARD, 0)); await g.slide(a, 12, 20); await g.wait(500); await g.key("Escape"); await g.wait(700); await g.record("abandon"); await g.up(); await g.wait(400); await g.record("abandon, relache");
  await g.open(); await g.random(0.9); for (const [from, lane] of [[0, 1], [0, 2], [1, 0]]) await haul(g, await g.at(CARD, from), await toward(g, from, LIST, lane, 0.5, 0.3), `a la suite ${from} ${lane}`);
  await g.open(); await g.random(0.9); for (let i = 0; i < 3; i++) if ((await g.count(`${LANE}:last-child ${CARD}`)) > 0) { const n = (await g.count(CARD)) - 1; await haul(g, await g.at(CARD, n), await toward(g, n, LIST, 0, 0.5, 0.3), `vider ${i}`); }
  const n = (await g.count(CARD)) - 1; await haul(g, await g.at(CARD, n), await toward(g, n, LIST, 2), "dans la colonne vide");
});
const boardLanes = boards("colonnes", "1|2|6", async (g) => {
  const shift = async (from, to, k = 1) => { const a = await g.at(LANE_GRIP, from), b = await g.at(LANE_GRIP, to); return [(b[0] - a[0]) * k, 5]; };
  await g.move(await g.at(LANE, 0)); await g.wait(400); await g.record("survol");
  for (const [from, to, k] of [[0, 1, 1], [0, 2, 1], [2, 0, 1.05], [1, 2, 0.45], [1, 0, 0.6]]) { await g.open(); await g.random(0.9); await haul(g, await g.at(LANE_GRIP, from), await shift(from, to, k), `colonne ${from} vers ${to} x${k}`); }
  await g.open(); await g.random(0.9); await g.down(await g.at(LANE_GRIP, 0)); await g.slide(await shift(0, 2), 12, 20); await g.wait(400); await g.key("Escape"); await g.wait(700); await g.record("abandon"); await g.up(); await g.wait(300); await g.record("abandon, relache");
});
const boardKeys = boards("clavier", "\\d", async (g) => {
  const held = async (selector, i, keys, name) => {
    await g.open(); await g.random(0.9); await g.poke(`document.querySelectorAll("${selector}")[${i}].tabIndex = 0`); await g.focus(selector, i); await g.key(" "); await g.wait(400); await g.record(`${name} : prise`);
    for (const [at, k] of keys.entries()) { await g.key(k); await g.wait(700); await g.record(`${name} : ${k} ${at}`); }
    await g.key(" "); await g.wait(900); await g.record(`${name} : pose`);
  };
  if (await g.count(LANE_GRIP)) { await held(LANE_GRIP, 0, ["ArrowRight", "ArrowRight", "ArrowLeft"], "colonne 0"); await held(LANE_GRIP, 2, ["ArrowLeft", "ArrowDown"], "colonne 2"); }
  await held(slot("kanban-item-handle"), 0, ["ArrowDown", "ArrowRight", "ArrowLeft"], "carte 0"); await held(slot("kanban-item-handle"), 3, ["ArrowLeft", "ArrowUp", "ArrowDown"], "carte 3");
  await g.open(); await g.random(0.9); await g.poke(`document.querySelector("${slot("kanban-item-handle")}").tabIndex = 0`); await g.focus(slot("kanban-item-handle"), 0); await g.key("Enter"); await g.wait(200); await g.key("ArrowRight"); await g.wait(600); await g.key("Escape"); await g.wait(700); await g.record("abandon");
  await g.open(); for (let i = 0; i < 6; i++) { await g.key("Tab"); await g.wait(250); await g.record(`Tab ${i}`); }
});
const boardTouch = boards("doigt", "\\d", async (g) => {
  const by = await toward(g, 0, LIST, 1, 0.5, 0.4); await g.random(0.9); await g.touch(await g.at(CARD, 0)); await g.wait(400); await g.slide(by, 10, 20); await g.wait(600); await g.record("doigt"); await g.lift(); await g.wait(900); await g.record("doigt leve");
  await g.open(); await g.random(0.9); await g.touch(await g.at(CARD, 0)); await g.slide(by, 8, 10); await g.wait(400); await g.record("doigt vif"); await g.lift(); await g.wait(500); await g.record("doigt vif leve");
});
const boardSave = boards("enregistrement", "6", async (g) => {
  for (const chance of [0.9, 0.1]) {
    const name = `hasard ${chance}`;
    await g.open(); await g.random(chance); await haul(g, await g.at(CARD, 0), await toward(g, 0, LIST, 1, 0.5, 0.4), name, { settled: 350 }); await g.wait(900); await g.record(`${name} : reponse`); await g.wait(5500); await g.record(`${name} : fini`);
    await g.open(); await g.random(chance); const a = await g.at(LANE_GRIP, 0), b = await g.at(LANE_GRIP, 1); await haul(g, a, [b[0] - a[0], 4], `${name}, colonne`, { settled: 350 }); await g.wait(1000); await g.record(`${name}, colonne : reponse`);
  }
});

// ------------------------------------------------------------------ arborescence
const branches = (name, only, play) => ({ name: `arbre-${name}`, on: (id) => new RegExp(`^c-tree-(${only})$`).test(id), play });
const BRANCH = slot("tree-item");
const treeMouse = branches("souris", "\\d", async (g) => {
  await g.move(await g.at(BRANCH, 1)); await g.wait(250); await g.record("survol");
  for (const i of [0, 2, 0, 1, 3, 1]) { await g.click(await g.at(BRANCH, i)); await g.wait(250); await g.record(`clic ${i}`); }
  const n = await g.count(BRANCH); await g.click(await g.at(BRANCH, n - 1)); await g.wait(250); await g.record("dernier"); await g.double(await g.at(BRANCH, 0)); await g.wait(250); await g.record("double clic");
});
const treeKeys = branches("clavier", "\\d", async (g) => {
  await g.key("Tab"); await g.wait(250); await g.record("Tab");
  for (const [i, k] of ["ArrowDown", "ArrowDown", "ArrowLeft", "ArrowLeft", "ArrowDown", "ArrowRight", "ArrowRight", "ArrowRight", "ArrowUp", "End", "ArrowDown", "ArrowRight", "ArrowLeft", "ArrowLeft", "Home", "ArrowUp", "ArrowLeft", "ArrowLeft", "Enter", " ", "Shift+ArrowDown", "Ctrl+ArrowDown", "ArrowDown", "Tab", "Shift+Tab"].entries()) { await g.key(k); await g.wait(300); await g.record(`${k} ${i}`); }
});
const treeChecks = branches("cases", "7", async (g) => {
  const box = slot("checkbox"); for (const i of [0, 1, 0, 4]) { await g.click(await g.at(box, i)); await g.wait(250); await g.record(`case ${i}`); }
  await g.click(await g.at(BRANCH, 0)); await g.wait(250); await g.click(await g.at(BRANCH, 0)); await g.wait(250); await g.record("replie puis deplie"); await g.key("ArrowDown"); await g.wait(250); await g.key("Enter"); await g.wait(250); await g.record("Entree sur une case");
  await g.key("Tab"); await g.wait(250); await g.record("Tab"); await g.key(" "); await g.wait(250); await g.record("Espace");
});

// ------------------------------------------------------------------ telephone
const dial = (name, only, play) => ({ name: `telephone-${name}`, on: (id) => new RegExp(`^c-phone-input-(${only})$`).test(id), play });
const DIAL = slot("input"), NATION = slot("combobox-trigger"), SEEK = slot("input-group-control"), NATIONS = slot("combobox-item");
const spell = async (g, text, name) => { for (const [i, k] of [...text].entries()) { await g.key(k); await g.wait(60); await g.record(`${name} : ${k} ${i}`); } };
const dialType = dial("frappe", "[1235678]", async (g) => {
  await g.click(await g.at(DIAL)); await g.wait(150); await g.record("focus"); await spell(g, "+33612345678", "indicatif");
  for (let i = 0; i < 12; i++) { await g.key("Backspace"); await g.wait(60); await g.record(`efface ${i}`); }
  await spell(g, "2125550199", "national"); await g.key("Home"); await g.key("ArrowRight"); await g.key("ArrowRight"); await spell(g, "44", "au milieu"); await g.key("Delete"); await g.wait(60); await g.record("suppression");
  await g.key("Ctrl+a"); await spell(g, "0a7-", "remplace"); await g.key("Ctrl+a"); await g.key("Backspace"); await g.wait(60); await g.record("vide");
  for (const text of ["+44 20 7946 0958", "06 12 34 56 78", "(212) 555-0123 poste 4", "0032470123456"]) { await g.open(); await g.click(await g.at(DIAL)); await g.key("Ctrl+a"); await g.paste(text); await g.wait(100); await g.record(`colle ${text}`); }
});
const dialPick = dial("pays", "[1235678]", async (g) => {
  const pick = async (text, i, name) => { await g.click(await g.at(NATION)); await g.wait(400); await g.record(`${name} : ouvert`); await g.key("Ctrl+a"); if (text) await spell(g, text, name); else { await g.key("Backspace"); await g.wait(100); } await g.click(await g.at(NATIONS, i)); await g.wait(500); await g.record(`${name} : choisi`); };
  await pick("bel", 1, "belgique"); await spell(g, "0470123456", "numero"); await pick("", 3, "tous"); await pick("united", 1, "royaume"); await spell(g, "79", "suite");
  await g.click(await g.at(NATION)); await g.wait(400); await g.key("Ctrl+a"); await spell(g, "zzz", "rien"); await g.key("Escape"); await g.wait(400); await g.record("echap"); await g.click(await g.at(NATION)); await g.wait(400); await g.record("rouvert"); await g.click([4, 4]); await g.wait(400); await g.record("clic dehors");
});
const dialKeys = dial("clavier", "\\d", async (g) => {
  for (let i = 0; i < 3; i++) { await g.key("Tab"); await g.wait(150); await g.record(`Tab ${i}`); }
  await g.open(); await g.key("Tab"); await g.key("Enter"); await g.wait(400); await g.record("Entree");
  for (const [i, k] of ["ArrowDown", "ArrowDown", "ArrowUp", "ArrowUp", "ArrowUp", "End", "Home", "ArrowDown", "Enter"].entries()) { await g.key(k); await g.wait(350); await g.record(`${k} ${i}`); }
  await g.open(); await g.key("Tab"); await g.key("ArrowDown"); await g.wait(400); await g.record("fleche"); await spell(g, "fra", "cherche"); await g.key("ArrowDown"); await g.key("Enter"); await g.wait(500); await g.record("france"); await spell(g, "61", "puis");
  await g.open(); await g.key("Tab"); await spell(g, "ca", "sans ouvrir"); await g.key(" "); await g.wait(400); await g.record("espace"); await g.key("Tab"); await g.wait(400); await g.record("sortie");
});
const dialTouch = dial("doigt", "[17]", async (g) => {
  await g.touch(await g.at(NATION)); await g.lift(); await g.wait(500); await g.record("ouvert au doigt"); await g.touch(await g.at(NATIONS, 2)); await g.lift(); await g.wait(500); await g.record("choisi au doigt");
});

// ------------------------------------------------------------------ emojis
const smiley = (name, only, play) => ({ name: `emoji-${name}`, on: (id) => new RegExp(`^c-emoji-picker-(${only})$`).test(id), play });
const FACE = slot("emoji-picker-emoji"), FACES = slot("emoji-picker-list"), FACE_OPEN = slot("emoji-picker-trigger"), FACE_SEEK = slot("emoji-picker-search"), FACE_TAB = slot("emoji-picker-category"), FACE_TONE = slot("emoji-picker-skin-tone");
const faces = async (g, name) => { if (await g.count(FACE_OPEN)) { await g.click(await g.at(FACE_OPEN)); await g.wait(900); } if (name) await g.record(name); };
const smileyMouse = smiley("souris", "\\d", async (g) => {
  await g.wait(1000); await g.record("charge"); await faces(g, "ouvert");
  for (const i of [0, 1, 9, 20]) { await g.move(await g.at(FACE, i)); await g.wait(120); await g.record(`survol ${i}`); }
  await g.click(await g.at(FACE, 9)); await g.wait(600); await g.record("choisi"); await faces(g, "apres un choix"); await g.click(await g.at(FACE, 2)); await g.wait(600); await g.record("second choix");
  await faces(g, "encore"); await g.click(await g.at(FACE, 2)); await g.wait(600); await g.record("le meme");
  await g.open(); await g.wait(1000); await faces(g); for (const i of [3, 7, 0, 5]) { await g.click(await g.at(FACE_TAB, i)); await g.wait(500); await g.record(`categorie ${i}`); }
  const at = await g.at(FACES); for (const by of [300, 600, 1500, -900]) { await g.move(at); await g.wheel(at, 0, by); await g.wait(500); await g.record(`molette ${by}`); }
  await g.click(await g.at(FACE, 4)); await g.wait(600); await g.record("choisi plus bas");
});
const smileyKeys = smiley("clavier", "\\d", async (g) => {
  await g.wait(1000); if (await g.count(FACE_OPEN)) { await g.focus(FACE_OPEN); await g.key("Enter"); await g.wait(900); } else await g.click(await g.at(FACE_SEEK));
  await g.record("ouvert");
  for (const [i, k] of ["ArrowDown", "ArrowRight", "ArrowRight", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowUp", "End", "Home", "PageDown", "PageDown", "PageUp", "Ctrl+End", "Ctrl+Home", "ArrowLeft", "ArrowUp", "ArrowUp"].entries()) { await g.key(k); await g.wait(200); await g.record(`${k} ${i}`); }
  await g.key("ArrowDown"); await g.key("ArrowRight"); await g.key("Enter"); await g.wait(600); await g.record("Entree");
  await g.open(); await g.wait(1000); await faces(g); for (let i = 0; i < 6; i++) { await g.key("Tab"); await g.wait(200); await g.record(`Tab ${i}`); } for (let i = 0; i < 3; i++) { await g.key("Shift+Tab"); await g.wait(200); await g.record(`Shift+Tab ${i}`); }
  await g.open(); await g.wait(1000); await faces(g); await g.focus(FACE_TAB, 0); for (const k of ["ArrowRight", "ArrowRight", "End", "Home", "ArrowRight"]) { await g.key(k); await g.wait(200); await g.record(`categories ${k}`); } await g.key("Enter"); await g.wait(500); await g.record("categorie validee"); await g.key("Escape"); await g.wait(500); await g.record("Echap");
});
const smileySeek = smiley("recherche", "\\d", async (g) => {
  await g.wait(1000); await faces(g); await g.click(await g.at(FACE_SEEK)); await spell(g, "heart", "coeur"); await g.wait(400); await g.record("pose"); await g.key("ArrowDown"); await g.wait(150); await g.record("fleche"); await g.key("ArrowRight"); await g.wait(150); await g.record("droite");
  await g.key("Enter"); await g.wait(600); await g.record("Entree"); await faces(g, "rouvert"); await g.click(await g.at(FACE_SEEK)); await g.key("Ctrl+a"); await spell(g, "zzqx", "rien"); await g.wait(400); await g.record("rien trouve"); await g.key("Escape"); await g.wait(500); await g.record("Echap");
  await g.open(); await g.wait(1000); await faces(g); await g.click(await g.at(FACE_SEEK)); await spell(g, ":+1", "code"); await g.wait(400); await g.click(await g.at(slot("emoji-picker-search-clear"))); await g.wait(400); await g.record("efface"); await spell(g, "cat", "chat"); await g.click(await g.at(FACE_TAB, 3)); await g.wait(500); await g.record("categorie pendant la recherche");
});
const smileyTone = smiley("teint", "[1-8]", async (g) => {
  await g.wait(1000); await faces(g); for (const i of [3, 0, 5]) { await g.click(await g.at(FACE_TONE)); await g.wait(400); await g.record(`teints ${i} : ouvert`); await g.click(await g.at(slot("dropdown-menu-radio-item"), i)); await g.wait(500); await g.record(`teints ${i} : choisi`); }
  await g.click(await g.at(FACE_TAB, 1)); await g.wait(400); await g.click(await g.at(FACE_SEEK)); await spell(g, "wave", "main"); await g.wait(300); await g.key("Enter"); await g.wait(600); await g.record("main teintee");
});
const smileyTouch = smiley("doigt", "[1248]", async (g) => {
  await g.wait(1000); if (await g.count(FACE_OPEN)) { await g.touch(await g.at(FACE_OPEN)); await g.lift(); await g.wait(900); } await g.record("ouvert"); await g.touch(await g.at(FACE, 12)); await g.lift(); await g.wait(600); await g.record("choisi");
});
const smileyUse = smiley("usage", "[3-8]", async (g) => {
  await g.wait(1000); const n = +g.id.slice(-1);
  if (n === 3) { const pill = slot("toggle"); for (const i of [0, 0, 1, 2]) { await g.click(await g.at(pill, i)); await g.wait(400); await g.record(`reaction ${i}`); } await faces(g); for (const i of [0, 3]) { if (!(await g.count(FACES))) await faces(g); await g.click(await g.at(`${slot("popover-content")} button`, i)); await g.wait(600); await g.record(`rapide ${i}`); } }
  if (n === 4) { await faces(g); await g.random(0.4); await g.click(await g.at(`${slot("popover-content")} button`, 0)); await g.wait(600); await g.record("au hasard"); await faces(g); await g.click(await g.at(`${slot("popover-content")} button`, 1)); await g.wait(600); await g.record("retire"); await faces(g, "rouvert sans icone"); }
  if (n === 5) { const field = slot("input-group-control"); await g.click(await g.at(field)); await spell(g, "Nice", "texte"); for (const i of [0, 9, 17]) { await faces(g); await g.click(await g.at(FACE, i)); await g.wait(600); await g.record(`insere ${i}`); } await g.key("Enter"); await g.wait(400); await g.record("envoye"); await g.key("Enter"); await g.wait(200); await g.record("vide"); }
  if (n === 6) {
    const field = slot("input-group-control"); await g.click(await g.at(field)); await g.wait(200); await g.record("focus"); for (const k of ["End", "ArrowDown", "ArrowDown", "ArrowUp", "ArrowUp", "ArrowUp", "Enter"]) { await g.key(k); await g.wait(200); await g.record(`liste ${k}`); }
    await spell(g, "ok :tada: :sm", "suite"); await g.key("Escape"); await g.wait(200); await g.record("Echap"); await spell(g, "i", "revient"); await g.move(await g.at(slot("item"), 2)); await g.wait(200); await g.record("survol"); await g.click(await g.at(slot("item"), 3)); await g.wait(300); await g.record("clic");
    await spell(g, ":ro", "milieu"); await g.key("ArrowLeft"); await g.wait(200); await g.record("caret recule"); await g.key("ArrowRight"); await g.wait(200); await g.key("Tab"); await g.wait(300); await g.record("Tab"); await spell(g, ":he", "perdu"); await g.click([4, 4]); await g.wait(300); await g.record("focus perdu"); await g.click(await g.at(field)); await g.wait(300); await g.record("revenu");
    await faces(g, "selecteur"); await g.click(await g.at(FACE, 5)); await g.wait(600); await g.record("insere"); await g.key("Ctrl+Enter"); await g.wait(400); await g.record("publie"); await g.key("Enter"); await g.wait(300); await g.record("vide");
  }
  if (n === 7) { const note = slot("textarea"); await g.click(await g.at(note)); await spell(g, "Merci, bravo", "note"); for (const [i, k] of ["ArrowLeft", "Home", "End"].entries()) { await g.key(k); await faces(g); await g.click(await g.at(FACE, 3 + i)); await g.wait(600); await g.record(`insere ${i}`); } const send = `${slot("card-footer")} ${slot("button")}`; await g.click(await g.at(send, (await g.count(send)) - 1)); await g.wait(400); await g.record("envoye"); await g.click(await g.at(send, 0)); await g.wait(400); await g.record("annule"); }
});

// ------------------------------------------------------------------ questionnaire
const form = (name, only, play) => ({ name: `question-${name}`, on: (id) => new RegExp(`^c-questionnaire-(${only})$`).test(id), play });
const ASKED = `${slot("questionnaire-item")}[data-active]`, PICK = `${ASKED} ${slot("questionnaire-choice")}`, FREE = `${ASKED} ${slot("questionnaire-input")}`;
const stepTo = (name) => `${slot(`questionnaire-${name}`)}[data-visible]`;
const press = async (g, what, i, name, how = "click") => { if (!(await g.count(what))) return; const at = await g.at(what, i); if (how === "click") await g.click(at); else { await g.touch(at); await g.lift(); } await g.wait(150); await g.record(name); };
const formMouse = form("souris", "[1-7]", async (g) => {
  await press(g, stepTo("next"), 0, "suivant sans reponse"); await press(g, PICK, 1, "reponse 2"); await press(g, PICK, 0, "reponse 1"); await press(g, stepTo("next"), 0, "suivant"); await press(g, stepTo("previous"), 0, "precedent"); await press(g, PICK, 2, "reponse 3");
  for (let i = 0; i < 5 && (await g.count(stepTo("next"))); i++) { await press(g, stepTo("next"), 0, `avance ${i}`); await press(g, PICK, i % 3, `reponds ${i}`); }
  await press(g, stepTo("submit"), 0, "envoie"); await g.wait(300); await g.record("fin"); if (!(await g.count(ASKED))) { await press(g, slot("button"), 0, "recommence"); await press(g, PICK, 0, "nouvelle reponse"); await press(g, stepTo("next"), 0, "nouvelle suite"); }
});
const formKeys = form("clavier", "[1-7]", async (g) => {
  const go = async (...keys) => { for (const k of keys) { await g.key(k); await g.wait(120); await g.record(`${n++} ${k}`); } }; let n = 0;
  await g.focus(ASKED); await go("Ctrl+Enter", "ArrowDown", "ArrowDown", "ArrowUp", "Enter", "ArrowLeft", "ArrowRight", "ArrowRight", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowDown", "Space", "Ctrl+Enter", "b", "C", "z", "1", "Enter", "ArrowLeft", "Tab", "Tab", "Shift+Tab", "a", "Enter", "a", "Enter", "ArrowDown", "Ctrl+Enter", "ArrowDown", "Ctrl+Enter", "ArrowDown", "Ctrl+Enter");
});
const formTab = form("tabulation", "[1-7]", async (g) => { await g.focus(ASKED); for (let i = 0; i < 5; i++) { await g.key("Tab"); await g.wait(100); await g.record(`Tab ${i}`); if (i === 2) { await g.key("Space"); await g.wait(100); await g.record("Espace"); } } });
const formText = form("libre", "[35]", async (g) => {
  if (/5$/.test(g.id)) { await press(g, PICK, 1, "reponse"); await press(g, stepTo("next"), 0, "suivant"); }
  await press(g, PICK, 1, "choix"); await g.click(await g.at(FREE)); await g.record("champ"); for (const k of ["ArrowDown"]) { await g.key(k); await g.wait(120); await g.record(k); } await g.click(await g.at(FREE)); await spell(g, "Un ami", "texte");
  for (const k of ["ArrowUp", "ArrowLeft", "Home", "Enter", "ArrowLeft", "Enter"]) { await g.key(k); await g.wait(120); await g.record(k); }
  if (!(await g.count(FREE))) await press(g, stepTo("previous"), 0, "precedent"); await press(g, PICK, 0, "choix repris"); await g.click(await g.at(FREE)); await spell(g, "x", "encore"); await g.key("Ctrl+a"); await g.key("Delete"); await g.wait(120); await g.record("vide"); await press(g, stepTo("next"), 0, "suivant vide"); await spell(g, "  ", "blancs"); await spell(g, "ok", "texte"); await g.key("Ctrl+Enter"); await g.wait(150); await g.record("valide");
  await press(g, PICK, 0, "suite"); await press(g, stepTo("next"), 0, "encore"); await press(g, PICK, 0, "derniere"); await press(g, stepTo("submit"), 0, "envoie");
});
const formSkip = form("passer", "5", async (g) => {
  await press(g, PICK, 0, "reponse"); await press(g, stepTo("next"), 0, "suivant"); await press(g, PICK, 2, "choix"); await press(g, stepTo("skip"), 0, "passe"); await press(g, stepTo("previous"), 0, "revient"); await g.key("ArrowRight"); await g.wait(120); await g.record("fleche"); await press(g, stepTo("previous"), 0, "revient encore"); await press(g, PICK, 1, "repond"); await g.click(await g.at(FREE)); await spell(g, "note", "texte"); await press(g, stepTo("skip"), 0, "passe le texte"); await press(g, stepTo("previous"), 0, "revient au texte"); await press(g, stepTo("next"), 0, "suivant"); await press(g, PICK, 0, "derniere"); await press(g, stepTo("submit"), 0, "envoie"); await press(g, slot("button"), 0, "recommence");
});
const formClash = form("conflit", "6", async (g) => {
  for (const [i, n] of [2, 0, 1].entries()) { await press(g, PICK, n, `reponse ${i}`); await press(g, stepTo(i < 2 ? "next" : "submit"), 0, `suite ${i}`); }
  await press(g, stepTo("next"), 0, "bloque"); await press(g, stepTo("previous"), 0, "region"); await press(g, stepTo("next"), 0, "plan"); await press(g, PICK, 1, "autre plan"); await press(g, stepTo("next"), 0, "signataire"); await press(g, stepTo("submit"), 0, "envoie"); await press(g, slot("button"), 0, "recommence");
});
const formBranch = form("branche", "7", async (g) => {
  await press(g, PICK, 1, "equipe"); await press(g, PICK, 0, "seul"); await press(g, PICK, 2, "agence"); await press(g, stepTo("next"), 0, "proprietaire"); await press(g, PICK, 3, "choisi"); await press(g, stepTo("next"), 0, "import"); await press(g, slot("button"), 0, "remise a zero"); await press(g, PICK, 1, "equipe encore"); await press(g, stepTo("next"), 0, "proprietaire vide"); await press(g, PICK, 1, "choisi encore"); await press(g, stepTo("previous"), 0, "retour"); await press(g, PICK, 0, "seul encore"); await press(g, stepTo("next"), 0, "saute"); await press(g, PICK, 0, "import choisi"); await press(g, stepTo("next"), 0, "date"); await press(g, PICK, 0, "date choisie"); await press(g, stepTo("submit"), 0, "envoie");
});
const formTouch = form("doigt", "[1-7]", async (g) => { for (let i = 0; i < 3; i++) { await press(g, PICK, i, `reponse ${i}`, "touch"); await press(g, stepTo("next"), 0, `suivant ${i}`, "touch"); } await press(g, stepTo("previous"), 0, "precedent", "touch"); });

// ------------------------------------------------------------------ defileur de messages
const CHAT = slot("message-scroller-viewport"), CHAT_JUMP = slot("message-scroller-button");
const chat = (name, only, play) => ({ name: `message-${name}`, on: (id) => new RegExp(`^c-message-scroller-(${only})$`).test(id), play: async (g) => { await g.wait(500); await play(g); } });
/** Ou en est le defilement, et a combien de la fin. */
const track = async (g, name) => { await g.poke(`(() => { const v = document.querySelector('${CHAT}'); document.body.dataset.reel = [v.scrollTop, v.scrollHeight - v.clientHeight - v.scrollTop, v.scrollHeight].map(Math.round).join(" / "); })()`); const at = await g.read("body", 0, "data-reel"); await g.poke("delete document.body.dataset.reel"); g.note(`${name} : defilement`, at); await g.record(name); };
const roll = async (g, dy, name, pause = 500) => { await g.wheel(await g.at(CHAT), 0, dy); await g.wait(pause); await track(g, name); };
const jump = async (g, name) => { if ((await g.read(CHAT_JUMP, 0, "data-active")) === "false") return g.note(name, "bouton inactif"); await g.click(await g.at(CHAT_JUMP)); await g.wait(1300); await track(g, name); };
const chatWheel = chat("molette", "[13456]", async (g) => {
  await track(g, "ouvert"); await roll(g, -150, "remonte"); await roll(g, -5000, "tout en haut"); await roll(g, 40, "redescend"); await jump(g, "bouton"); await roll(g, -300, "remonte encore"); await roll(g, 9000, "fin");
});
const chatKeys = chat("clavier", "[13456]", async (g) => {
  await g.focus(CHAT); await track(g, "focus"); for (const k of ["Home", "PageDown", "ArrowDown", "End", "PageUp"]) { await g.key(k); await g.wait(700); await track(g, k); }
  for (let i = 0; i < 2; i++) { await g.key("Tab"); await g.wait(150); await g.record(`Tab ${i}`); } await g.key("Enter"); await g.wait(1300); await track(g, "Entree");
});
const chatStream = chat("flux", "2", async (g) => {
  const done = async () => { for (let i = 0; i < 90 && (await g.read(slot("message-scroller-content"), 0, "aria-busy")) !== "false"; i++) await g.wait(250); await g.wait(500); };
  const last = slot("button") + ":not(" + CHAT_JUMP + ")";
  await done(); await track(g, "fini"); await g.click(await g.at(last)); await g.wait(1500); await roll(g, -200, "lu pendant le flux", 100).catch(() => {}); await done(); await track(g, "fini sans suivre"); await jump(g, "bouton");
  await g.click(await g.at(last)); await g.wait(1500); await g.wheel(await g.at(CHAT), 0, -200); await g.wait(500); await g.click(await g.at(CHAT_JUMP)); await done(); await track(g, "suivi repris");
});
const chatSend = chat("envoi", "3", async (g) => {
  const field = slot("input-group-control"); await g.click(await g.at(field)); await g.record("champ"); await g.key("Enter"); await g.wait(200); await track(g, "vide");
  await spell(g, "Et la suite ?", "texte"); await g.key("Enter"); await g.wait(600); await track(g, "question"); await g.wait(1500); await track(g, "reponse");
  await spell(g, "Encore", "texte 2"); await g.click(await g.at(slot("button") + "[type=submit]")); await g.wait(400); await track(g, "question 2"); await g.click(await g.at(field)); await spell(g, "Vite", "texte 3"); await g.key("Enter"); await g.wait(2500); await track(g, "reponse 3"); await roll(g, -5000, "remonte"); await spell(g, "Depuis le haut", "texte 4"); await g.key("Enter"); await g.wait(2500); await track(g, "reponse 4"); await jump(g, "bouton");
});
const chatOpen = chat("ouverture", "4", async (g) => {
  const tab = slot("tabs-trigger"); for (const i of [0, 1, 2, 0]) { await g.click(await g.at(tab, i)); await g.wait(700); await track(g, `position ${i}`); } await roll(g, 200, "molette"); await g.click(await g.at(tab, 2)); await g.wait(700); await track(g, "rouvert"); for (const k of ["ArrowLeft", "ArrowLeft", "Enter"]) { await g.key(k); await g.wait(700); await track(g, k); }
});
const chatBefore = chat("anterieurs", "5", async (g) => {
  const more = `${slot("card-action")} ${slot("button")}`; await track(g, "ouvert"); await roll(g, -5000, "haut"); await roll(g, 60, "un peu plus bas"); await g.click(await g.at(more)); await g.wait(200); await g.record("charge"); await g.wait(1000); await track(g, "charge 1");
  await roll(g, -5000, "haut encore"); if ((await g.read(more, 0, "disabled")) === null) { await g.click(await g.at(more)); await g.wait(1200); await track(g, "charge 2"); } await jump(g, "bouton"); if ((await g.read(more, 0, "disabled")) === null) { await g.click(await g.at(more)); await g.wait(1200); } await track(g, "fin");
});
const chatTurns = chat("tours", "6", async (g) => {
  const step = `${slot("card-footer")} ${slot("button")}`; await track(g, "ouvert"); for (const i of [0, 0, 1, 0, 0, 0, 0]) { if ((await g.read(step, i, "disabled")) !== null) { g.note(`pas ${i}`, "inactif"); continue; } await g.click(await g.at(step, i)); await g.wait(1300); await track(g, `pas ${i}`); } await roll(g, 350, "molette"); await roll(g, 9000, "fin"); await jump(g, "bouton");
});
const chatTouch = chat("doigt", "[13456]", async (g) => {
  await g.touch(await g.at(CHAT)); await g.slide([0, 140], 8); await g.wait(250); await g.lift(); await g.wait(1200); await g.record("remonte"); if ((await g.read(CHAT_JUMP, 0, "data-active")) !== "false") { await g.touch(await g.at(CHAT_JUMP)); await g.lift(); await g.wait(1300); await track(g, "bouton"); }
});

// ------------------------------------------------------------------ barre laterale
const bar = (name, only, play) => ({ name: `barre-${name}`, on: (id) => new RegExp(`^c-sidebar-(${only})$`).test(id), play });
const BAR_TOGGLE = slot("sidebar-trigger"), BAR_ROW = slot("sidebar-menu-button"), SLIDE_MS = 350;
const barToggle = bar("replier", "[1245]", async (g) => {
  for (const i of [0, 1, 2]) { await g.click(await g.at(BAR_TOGGLE)); await g.wait(SLIDE_MS); await g.record(`bouton ${i}`); }
  for (const i of [0, 1]) { await g.key("Ctrl+b"); await g.wait(SLIDE_MS); await g.record(`Ctrl+B ${i}`); }
  await g.key("b"); await g.wait(100); await g.record("b seul"); await g.focus(BAR_TOGGLE); await g.key("Enter"); await g.wait(SLIDE_MS); await g.record("Entree");
});
const barRail = bar("bord", "2", async (g) => {
  const rail = slot("sidebar-rail"); await g.move(await g.at(BAR_ROW, 2)); await g.wait(900); await g.record("survol ouverte"); await g.click(await g.at(rail)); await g.wait(SLIDE_MS); await g.record("bord");
  for (const i of [2, 4, 0]) { await g.move(await g.at(BAR_ROW, i)); await g.wait(900); await g.record(`infobulle ${i}`); } await g.focus(BAR_ROW, 3); await g.wait(900); await g.record("infobulle au clavier"); await g.click(await g.at(rail)); await g.wait(SLIDE_MS + 300); await g.record("bord encore");
});
const barMenus = bar("menus", "[14]", async (g) => {
  const menu = slot("dropdown-menu-trigger"), item = slot("dropdown-menu-item"), count = await g.count(menu); await g.move(await g.at(BAR_ROW, 3)); await g.wait(200); await g.record("survol d'une ligne");
  for (let i = 0; i < Math.min(count, 4); i++) { const n = i === 3 ? count - 1 : i; await g.click(await g.at(menu, n)); await g.wait(400); await g.record(`menu ${n}`); await g.click(await g.at(item, 1)); await g.wait(400); await g.record(`choix ${n}`); }
  await g.focus(menu, 0); await g.key("Enter"); await g.wait(400); await g.record("au clavier"); await g.key("ArrowDown"); await g.key("ArrowDown"); await g.key("Enter"); await g.wait(400); await g.record("choisi au clavier");
});
const barSeek = bar("recherche", "[35]", async (g) => {
  const field = g.id.endsWith("3") ? slot("sidebar-input") : slot("input-group-control"); await g.click(await g.at(field)); for (const [text, name] of [["co", "co"], ["l", "col"], ["zz", "rien"]]) { await spell(g, text, name); await g.wait(400); await g.record(`${name}, pose`); }
  await g.key("Ctrl+a"); await spell(g, "Data ", "data"); await g.wait(400); await g.record("data, pose"); await g.key("Enter"); await g.wait(100); await g.record("Entree"); await g.key("Ctrl+a"); await g.key("Delete"); await g.wait(400); await g.record("vide");
});
const barTree = bar("arbre", "3", async (g) => {
  const head = slot("sidebar-group-label"); for (const i of [0, 1, 1, 2]) { await g.click(await g.at(head, i)); await g.wait(400); await g.record(`section ${i}`); } for (const i of [3, 7, 8]) { await g.click(await g.at(BAR_ROW, i)); await g.wait(200); await g.record(`page ${i}`); }
  await g.focus(head, 0); for (const k of ["Space", "Tab", "Enter", "Tab", "Tab", "Space", "Shift+Tab"]) { await g.key(k); await g.wait(300); await g.record(k); }
});
const barLoad = bar("charge", "5", async (g) => {
  await g.random(0.5); const again = slot("sidebar-group-action"); await g.click(await g.at(again)); await g.wait(200); await g.record("charge"); await g.wait(1000); await g.record("charge finie"); await g.click(await g.at(again)); await g.wait(500); await g.click(await g.at(again)); await g.wait(600); await g.record("relance"); await g.wait(600); await g.record("fini");
  await g.click(await g.at(slot("input-group-control"))); await spell(g, "pay", "filtre"); await g.click(await g.at(slot("input-group-button"))); await g.wait(200); await g.record("efface");
});
const barNarrow = bar("petit-ecran", "[1-5]", async (g) => {
  await g.size(390); await g.wait(400); await g.record("etroit"); if (await g.count(BAR_TOGGLE)) {
    await g.click(await g.at(BAR_TOGGLE)); await g.wait(600); await g.record("tiroir ouvert"); await g.key("Escape"); await g.wait(600); await g.record("Echap"); await g.key("Ctrl+b"); await g.wait(600); await g.record("Ctrl+B"); await g.click([380, 500]); await g.wait(600); await g.record("clic a cote"); await g.click(await g.at(BAR_TOGGLE)); await g.wait(600);
  }
  await g.size(1280); await g.wait(600); await g.record("large");
});

// ------------------------------------------------------------------ frises a etapes
const route = (name, id, play) => ({ name: `frise-${name}`, on: (it) => it === id, play });
const STAGE = slot("stepper-trigger"), STAGES = slot("carousel");
/** Precedent (1 avant la fin) et Suivant (dernier) des boutons. */
const turn = async (g, forward, name) => { const n = await g.count(slot("button")); await g.click(await g.at(slot("button"), n - (forward ? 1 : 2))); await g.wait(900); await g.record(name); };
const routeWide = route("large", "c-stepper-18", async (g) => {
  await g.wait(400); await g.record("depart"); for (const i of [0, 2, 4]) { await g.click(await g.at(STAGE, i)); await g.wait(700); await g.record(`etape ${i}`); }
  for (const [i, k] of ["ArrowRight", "ArrowRight", "ArrowLeft", "ArrowLeft", "End", "Home", "Enter", "ArrowRight", " ", "Tab", "Shift+Tab"].entries()) { await g.key(k); await g.wait(700); await g.record(`${k} ${i}`); }
  for (let i = 0; i < 5; i++) await turn(g, true, `suivant ${i}`); for (let i = 0; i < 6; i++) await turn(g, false, `precedent ${i}`);
});
const routeNarrow = route("etroite", "c-stepper-18", async (g) => {
  await g.size(390); await g.open(); await g.wait(900); await g.record("depart");
  for (let i = 0; i < 4; i++) await turn(g, false, `precedent ${i}`); for (let i = 0; i < 5; i++) await turn(g, true, `suivant ${i}`);
  await g.open(); await g.wait(600); await g.click(await g.at(STAGE, 3)); for (const [i, k] of ["ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowRight", "End"].entries()) { await g.key(k); await g.wait(900); await g.record(`${k} ${i}`); }
});
const routeEdge = route("bord", "c-stepper-18", async (g) => {
  await g.size(390); await g.open(); await g.wait(900); const [x, y] = await g.at(STAGES); const left = [30, y], right = [360, y];
  await g.move(left); await g.wait(300); await g.move([32, y]); await g.wait(3500); await g.record("bord gauche"); await g.move([x, y]); await g.wait(500); await g.record("milieu");
  await g.move(right); await g.wait(4200); await g.record("bord droit"); await g.move([x, 5]); await g.wait(900); await g.record("dehors");
});
const LEAF = slot("tree-item");
const orderMouse = route("commandes", "c-stepper-20", async (g) => {
  await g.wait(300); await g.record("depart"); for (const i of [3, 5, 2, 6, 1, 1, 0, 1]) { await g.click(await g.at(LEAF, i)); await g.wait(400); await g.record(`ligne ${i}`); }
  await g.open(); await g.wait(300); for (let i = 0; i < 18; i++) await turn(g, true, `suivant ${i}`); for (let i = 0; i < 3; i++) await turn(g, false, `precedent ${i}`);
});
const orderMenu = route("commandes-menu", "c-stepper-20", async (g) => {
  const more = slot("dropdown-menu-trigger"), entry = slot("dropdown-menu-item"); await g.wait(300);
  await g.click(await g.at(more)); await g.wait(500); await g.record("ouvert"); await g.click(await g.at(entry, 1)); await g.wait(500); await g.record("choisi"); await g.key("ArrowDown"); await g.wait(300); await g.record("puis bas");
  await g.key("Enter"); await g.wait(400); await g.record("entree"); await g.key("Shift+F10"); await g.wait(500); await g.record("Maj F10"); await g.key("ArrowDown"); await g.wait(200); await g.record("bas"); await g.key("Escape"); await g.wait(500); await g.record("echap");
  await g.click(await g.at(LEAF, 2), RIGHT); await g.wait(500); await g.record("clic droit ailleurs"); await g.key(" "); await g.wait(400); await g.record("espace");
});
const orderKeys = route("commandes-clavier", "c-stepper-20", async (g) => {
  for (const [i, k] of ["Tab", "ArrowDown", "ArrowDown", "Enter", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowRight", "End", "ArrowRight", "ArrowDown", "Home", "Ctrl+a", "Shift+ArrowDown", "Enter", "Tab", "Shift+Tab", "Tab", "Tab", "Enter"].entries()) { await g.key(k); await g.wait(350); await g.record(`${k} ${i}`); }
});
const reviewMouse = route("revue", "c-stepper-21", async (g) => {
  await g.wait(300); await g.record("depart"); for (const i of [1, 3, 0, 0, 5, 9, 11, 12, 13]) { await g.click(await g.at(LEAF, i)); await g.wait(350); await g.record(`ligne ${i}`); }
  await g.open(); await g.wait(300); for (let i = 0; i < 29; i++) await turn(g, true, `suivant ${i}`); for (let i = 0; i < 4; i++) await turn(g, false, `precedent ${i}`);
  await g.open(); await g.wait(300); for (let i = 0; i < 4; i++) await turn(g, false, `arriere ${i}`);
});
const reviewKeys = route("revue-clavier", "c-stepper-21", async (g) => {
  for (const [i, k] of ["Tab", "ArrowDown", "Enter", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowDown", "Enter", "ArrowRight", "ArrowRight", "Enter", "Shift+ArrowDown", "Ctrl+a", "End", "Tab", "Enter", "Tab", "Enter", "Shift+Tab", "Shift+Tab"].entries()) { await g.key(k); await g.wait(350); await g.record(`${k} ${i}`); }
});
const fileSort = route("fichiers", "c-file-type-6", async (g) => {
  const head = slot("dropdown-menu-trigger"), entry = slot("dropdown-menu-item");
  if (!(await g.count(head))) { for (const i of [0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4]) { await g.click(await g.at("th button", i)); await g.wait(300); await g.record(`colonne ${i}`); } return; }
  for (let i = 0; i < 5; i++) for (const k of [0, 1]) { await g.click(await g.at(head, i)); await g.wait(400); await g.click(await g.at(entry, k)); await g.wait(500); await g.record(`colonne ${i} choix ${k}`); }
});

const GBAR = slot("gantt-bar"), GROW = slot("gantt-tree-cell"), GZOOM = slot("gantt-zoom") + " button";
// React mesure d'abord ses barres de defilement sans leur coin, puis se corrige au premier defilement : on le provoque.
const chart = (name, id, play) => route(name, id, async (g) => {
  const pane = slot("gantt-timeline-pane"); await g.wait(400); await g.wheel(await g.at(pane), 40, 0); await g.wait(400); await g.wheel(await g.at(pane), -40, 0); await g.wait(500); await g.move([1270, 890]); await play(g);
});
const ganttMove = chart("gantt-deplace", "c-gantt-2", async (g) => {
  await g.wait(400); await g.record("depart"); const p = await g.at(GBAR, 3); await g.move(p); await g.wait(900); await g.record("survol");
  await g.down(p); await g.slide([3, 0]); await g.wait(60); await g.record("trois pixels"); await g.slide([90, 0]); await g.wait(100); await g.record("glisse"); await g.slide([-30, 80]); await g.wait(100); await g.record("plus bas"); await g.up(); await g.wait(500); await g.record("pose");
  await g.down(await g.at(GBAR, 2)); await g.slide([-120, 0]); await g.wait(80); await g.record("a gauche"); await g.key("Escape"); await g.wait(200); await g.record("annule"); await g.up(); await g.wait(300); await g.record("relache");
  await g.click(await g.at(GBAR, 4)); await g.wait(500); await g.record("clic"); await g.click(await g.at(GBAR, 3)); await g.wait(500); await g.record("autre clic");
});
const ganttResize = chart("gantt-redimensionne", "c-gantt-2", async (g) => {
  const edge = slot("gantt-resize-handle"); await g.wait(400); const n = await g.count(edge); await g.note("poignees", n);
  for (const [i, dx] of [[7, 70], [6, -50], [8, 400], [5, -300]]) { await g.move(await g.at(GBAR, 3)); await g.down(await g.at(edge, i)); await g.slide([dx, 0]); await g.wait(120); await g.record(`tire ${i}`); await g.up(); await g.wait(500); await g.record(`lache ${i}`); }
});
const ganttKeys = chart("gantt-clavier", "c-gantt-2", async (g) => {
  await g.wait(400); await g.focus(GBAR); await g.wait(500); await g.record("au focus");
  for (const [i, k] of ["Alt+ArrowRight", "Alt+ArrowRight", "Alt+ArrowLeft", "Alt+Shift+ArrowRight", "Alt+Shift+ArrowLeft", "ArrowRight", "ArrowDown", "Enter", "Escape", "Tab", "Shift+Tab", " ", "Delete"].entries()) { await g.key(k); await g.wait(350); await g.record(`${k} ${i}`); }
});
const ganttTab = chart("gantt-tab", "c-gantt-2", async (g) => { await g.wait(400); for (let i = 0; i < 30; i++) { await g.key("Tab"); await g.wait(120); await g.record(`tab ${i}`); } });
const ganttNav = chart("gantt-nav", "c-gantt-2", async (g) => {
  const prev = slot("gantt-nav-prev"), next = slot("gantt-nav-next"), today = slot("gantt-nav-today"), scale = slot("gantt-scale-switcher"), option = slot("dropdown-menu-radio-item");
  await g.wait(400); for (const [i, b] of [next, next, prev, today, prev, prev, today].entries()) { await g.click(await g.at(b)); await g.wait(700); await g.record(`nav ${i}`); }
  await g.click(await g.at(scale)); await g.wait(500); await g.record("echelles");
  for (const i of [0, 1, 3, 4, 2]) { if (!(await g.count(option))) { await g.click(await g.at(scale)); await g.wait(400); } await g.note("choix", await g.count(option)); if (!(await g.count(option))) break; await g.click(await g.at(option, i)); await g.wait(800); await g.record(`echelle ${i}`); }
});
const ganttDate = chart("gantt-date", "c-gantt-2", async (g) => {
  await g.wait(400); await g.click(await g.at(slot("gantt-date-picker"))); await g.wait(600); await g.record("calendrier"); await g.click(await g.at("[data-day] button", 25)); await g.wait(800); await g.record("jour choisi");
});
const ganttZoom = chart("gantt-zoom", "c-gantt-2", async (g) => {
  await g.wait(400); for (const i of [1, 1, 1, 0, 0, 0, 0, 0, 0, 1]) { await g.click(await g.at(GZOOM, i)); await g.wait(500); await g.record(`zoom ${i}`); }
});
const ganttScroll = chart("gantt-defile", "c-gantt-2", async (g) => {
  const pane = slot("gantt-timeline-pane"); await g.wait(400); const p = await g.at(pane);
  for (const [i, [dx, dy]] of [[200, 0], [600, 0], [900, 0], [900, 0], [-1200, 0], [-1500, 0], [-1500, 0], [0, 120]].entries()) { await g.wheel(p, dx, dy); await g.wait(900); await g.record(`molette ${i}`); }
});
const ganttPan = chart("gantt-main", "c-gantt-2", async (g) => {
  await g.wait(400); const head = await g.at(slot("gantt-timeline-header")); await g.down(head); await g.slide([-200, 0]); await g.wait(100); await g.record("tire l'en-tete"); await g.up(); await g.wait(900); await g.record("lache");
  const [x, y] = await g.at(GBAR, 0); await g.down([x + 300, y]); await g.slide([160, 0]); await g.wait(100); await g.record("tire le fond"); await g.up(); await g.wait(900); await g.record("lache le fond");
});
const ganttSplit = chart("gantt-cloison", "c-gantt-2", async (g) => {
  const bar = slot("gantt-splitter"); await g.wait(400); for (const [i, dx] of [80, -200, 600, -900].entries()) { await g.down(await g.at(bar)); await g.slide([dx, 0]); await g.wait(100); await g.record(`tire ${i}`); await g.up(); await g.wait(300); await g.record(`lache ${i}`); }
  await g.focus(bar); for (const [i, k] of ["ArrowRight", "ArrowRight", "ArrowLeft", "Shift+ArrowRight", "Home", "End", "Enter"].entries()) { await g.key(k); await g.wait(150); await g.record(`${k} ${i}`); } await g.double(await g.at(bar)); await g.wait(300); await g.record("double");
});
const ganttRows = chart("gantt-lignes", "c-gantt-2", async (g) => {
  const grip = slot("gantt-row-grip"), box = slot("gantt-row-checkbox"); await g.wait(400); await g.move(await g.at(GROW, 1)); await g.wait(200); await g.record("survol de ligne");
  for (const i of [0, 2, 0]) { await g.click(await g.at(box, i)); await g.wait(250); await g.record(`case ${i}`); }
  for (const i of [0, 3, 3, 0]) { await g.click(await g.at(GROW + " button:not([data-slot])", i ? 1 : 0)); await g.wait(400); await g.record(`replie ${i}`); }
  for (const [i, dy] of [[1, 45], [5, 90], [2, -60], [0, 200]]) { await g.move(await g.at(GROW, i)); await g.down(await g.at(grip, i)); await g.slide([0, dy], 8); await g.wait(120); await g.record(`tire la ligne ${i}`); await g.up(); await g.wait(500); await g.record(`pose la ligne ${i}`); }
});
const ganttRowKeys = chart("gantt-lignes-clavier", "c-gantt-2", async (g) => {
  await g.wait(400); await g.focus(slot("gantt-row-grip")); for (const [i, k] of [" ", "ArrowDown", "ArrowDown", "ArrowUp", " ", "ArrowDown", "Alt+ArrowDown", "Alt+ArrowUp", "Enter", "ArrowDown", "Escape"].entries()) { await g.key(k); await g.wait(400); await g.record(`${k} ${i}`); }
});
const ganttCreate = chart("gantt-cree", "c-gantt-1", async (g) => {
  const tile = slot("gantt-schedule-hint"), cell = slot("gantt-tree-cell"); await g.wait(400); await g.record("depart"); const line = async (i) => (await g.at(cell, i))[1];
  const [x] = await g.at(GBAR, 3); await g.move([x, await line(10)]); await g.wait(500); await g.record("ligne libre"); await g.note("invites", await g.count(tile)); await g.click([x, await line(10)]); await g.wait(600); await g.record("planifie");
  await g.down([x - 60, await line(12)]); await g.slide([160, 0]); await g.wait(100); await g.record("trace"); await g.up(); await g.wait(600); await g.record("cree"); await g.click([x, await line(12)]); await g.wait(300); await g.record("occupee");
});
const ganttMenus = chart("gantt-menus", "c-gantt-2", async (g) => {
  await g.wait(400); await g.click(await g.at(GBAR, 3), RIGHT); await g.wait(500); await g.record("menu de barre"); await g.key("Escape"); await g.wait(300); await g.record("ferme"); await g.click(await g.at(GROW, 1), RIGHT); await g.wait(500); await g.record("menu de ligne"); await g.key("Escape"); await g.wait(300); await g.record("ferme 2");
});
const ganttChips = chart("gantt-pastilles", "c-gantt-2", async (g) => {
  const chip = slot("gantt-offscreen-chip"); await g.wait(400); await g.wheel(await g.at(slot("gantt-timeline-pane")), 900, 0); await g.wait(900); await g.record("loin"); const n = await g.count(chip); await g.note("pastilles", n);
  if (n) { await g.move(await g.at(chip)); await g.wait(700); await g.record("survol"); await g.click(await g.at(chip)); await g.wait(1200); await g.record("retour"); }
});
const ganttSettings = chart("gantt-reglages", "c-gantt-1", async (g) => {
  await g.wait(400); await g.click(await g.at(slot("popover-trigger"), (await g.count(slot("popover-trigger"))) - 1)); await g.wait(600); await g.record("reglages");
  for (let i = 0; i < 7; i++) { await g.click(await g.at(slot("switch"), i)); await g.wait(500); await g.record(`affichage ${i}`); }
  await g.click(await g.at(slot("tabs-trigger"), 1)); await g.wait(400); for (let i = 0; i < 5; i++) { await g.click(await g.at(slot("switch"), i)); await g.wait(300); await g.record(`conduite ${i}`); }
  await g.click(await g.at(slot("tabs-trigger"), 2)); await g.wait(400); for (let i = 1; i < 6; i++) { await g.click(await g.at(slot("radio-group-item"), i)); await g.wait(400); await g.record(`style ${i}`); }
  await g.click(await g.at(slot("tabs-trigger"), 3)); await g.wait(400); await g.record("region");
  for (const [k, i] of [[0, 2], [0, 5], [1, 3], [1, 1], [0, 4]]) { await g.click(await g.at(slot("select-trigger"), k)); await g.wait(500); await g.click(await g.at(slot("select-item"), i)); await g.wait(900); await g.record(`region ${k} ${i}`); }
  await g.click(await g.at(slot("popover-content") + " button", (await g.count(slot("popover-content") + " button")) - 1)); await g.wait(900); await g.record("defaut");
});
const ganttAdd = (id, n) => chart("gantt-ajoute", id, async (g) => {
  const add = slot("button"); await g.wait(400); let k = -1; for (let i = 0; i < (await g.count(add)); i++) if (/^Add/.test((await g.read(add, i)) ?? "")) k = i; await g.note("bouton", k >= 0);
  for (let i = 0; i < n && k >= 0; i++) { await g.click(await g.at(add, k)); await g.wait(500); await g.record(`ajout ${i}`); }
});
const ganttLinks = chart("gantt-liens", "c-gantt-7", async (g) => {
  await g.wait(400); await g.record("depart"); await g.down(await g.at(GBAR, 1)); await g.slide([80, 0]); await g.wait(150); await g.record("tire"); await g.up(); await g.wait(500); await g.record("pose"); await g.move(await g.at(GBAR, 5)); await g.wait(900); await g.record("jalon"); await g.down(await g.at(GBAR, 5)); await g.slide([60, 0]); await g.wait(150); await g.record("tire le jalon"); await g.up(); await g.wait(500); await g.record("jalon pose");
});
const ganttPlan = chart("gantt-prevu", "c-gantt-6", async (g) => {
  await g.wait(400); for (const i of [1, 2, 5]) { await g.move(await g.at(GBAR, i)); await g.wait(900); await g.record(`infobulle ${i}`); } await g.down(await g.at(GBAR, 2)); await g.slide([80, 0]); await g.wait(150); await g.record("tire"); await g.up(); await g.wait(500); await g.record("pose");
});

const EVENT = slot("event-calendar-event"), EVDAY = slot("event-calendar-month-cell"), EVCOL = slot("event-calendar-day-column"), EVALL = slot("event-calendar-all-day-cell"), EVGRIP = slot("event-calendar-resize-handle"), ECVIEW = slot("event-calendar-view-switcher"), EVOPT = slot("dropdown-menu-item");
const agenda = (name, id, play) => route(`evenements-${name}`, id, async (g) => {
  await g.wait(600); const view = async (i) => { await g.click(await g.at(ECVIEW)); await g.wait(400); await g.click(await g.at(EVOPT, i)); await g.wait(700); }; await play(g, view);
});
const pull = async (g, from, by, name) => { await g.down(from); await g.slide(by, 8); await g.wait(120); await g.record(`${name} tire`); await g.up(); await g.wait(500); await g.record(`${name} pose`); };
const evNav = agenda("nav", "c-event-calendar-1", async (g) => {
  const prev = slot("event-calendar-nav-prev"), next = slot("event-calendar-nav-next"), today = slot("event-calendar-nav-today"); await g.record("depart");
  for (const [i, b] of [next, next, today, prev, today].entries()) { await g.click(await g.at(b)); await g.wait(500); await g.record(`nav ${i}`); }
  await g.move(await g.at(next)); await g.wait(900); await g.record("infobulle"); await g.click(await g.at(ECVIEW)); await g.wait(500); await g.record("vues"); const n = await g.count(EVOPT); await g.note("vues", n); await g.key("Escape"); await g.wait(400);
  for (let i = 0; i < n; i++) { await g.click(await g.at(ECVIEW)); await g.wait(400); await g.click(await g.at(EVOPT, i)); await g.wait(700); await g.record(`vue ${i}`); await g.click(await g.at(next)); await g.wait(500); await g.record(`vue ${i} suivant`); await g.click(await g.at(today)); await g.wait(500); await g.record(`vue ${i} aujourd'hui`); }
});
const evMonth = agenda("mois", "c-event-calendar-1", async (g) => {
  const p = await g.at(EVENT, 1); await g.move(p); await g.wait(900); await g.record("survol"); await g.click(p); await g.wait(500); await g.record("clic");
  await g.down(await g.at(EVENT, 1)); await g.slide([3, 0]); await g.wait(60); await g.record("trois pixels"); await g.up(); await g.wait(300);
  for (const [i, by] of [[0, [170, 0]], [2, [-160, 90]], [3, [0, 120]], [5, [300, 0]]]) await pull(g, await g.at(EVENT, i, 0.3), by, `evenement ${i}`);
  await g.down(await g.at(EVENT, 1)); await g.slide([200, 0]); await g.key("Escape"); await g.wait(200); await g.record("annule"); await g.up(); await g.wait(300); await g.record("relache");
  for (let i = 0, n = await g.count(EVGRIP); i < n; i++) await pull(g, await g.at(EVGRIP, i), [i % 2 ? 180 : -180, 0], `poignee ${i}`);
});
const evDays = agenda("jours", "c-event-calendar-1", async (g) => {
  await g.move(await g.at(EVDAY, 9)); await g.wait(400); await g.record("survol de case"); await g.click(await g.at(EVDAY, 9, 0.5, 0.8)); await g.wait(400); await g.record("case"); await g.double(await g.at(EVDAY, 10, 0.5, 0.8)); await g.wait(400); await g.record("double");
  await g.down(await g.at(EVDAY, 1, 0.5, 0.8)); await g.slide([340, 0]); await g.wait(100); await g.record("trace"); await g.up(); await g.wait(400); await g.record("trace pose");
  const more = slot("event-calendar-more"); await g.note("en plus", await g.count(more)); for (let i = 0; i < (await g.count(more)); i++) { await g.click(await g.at(more, i)); await g.wait(500); await g.record(`en plus ${i}`); await g.key("Escape"); await g.wait(400); await g.record(`ferme ${i}`); }
  await g.click(await g.at(slot("event-calendar-month-day-number"), 11)); await g.wait(700); await g.record("numero");
});
const evWeek = agenda("semaine", "c-event-calendar-1", async (g, view) => {
  await view(1); await g.wheel(await g.at(slot("scroll-area-viewport")), 0, -120); await g.wait(500); await g.record("semaine"); const n = await g.count(EVCOL); await g.note("colonnes", n);
  await g.move(await g.at(EVENT, 2)); await g.wait(900); await g.record("survol");
  for (const [i, by] of [[0, [0, 60]], [1, [120, 0]], [2, [-130, -40]], [3, [0, 90]]]) { if (i < (await g.count(EVENT))) await pull(g, await g.at(EVENT, i), by, `evenement ${i}`); }
  for (const [i, dy] of [[0, -45], [1, 60], [3, -200]]) { await g.move(await g.at(EVENT, 1)); if (i < (await g.count(EVGRIP))) await pull(g, await g.at(EVGRIP, i), [0, dy], `poignee ${i}`); }
  const [x, y] = await g.at(EVCOL, 0); const top = (await g.at(slot("scroll-area-viewport"), 0, 0.5, 0.3))[1]; await g.move([x, top]); await g.wait(300); await g.record("creneau survole"); await g.click([x, top]); await g.wait(400); await g.record("creneau"); await pull(g, [x, top], [0, 110], "trace");
  await g.down([x, top]); await g.slide([300, 40]); await g.wait(100); await g.record("trace ailleurs"); await g.up(); await g.wait(300); await g.record("pose ailleurs");
});
const evAllDay = agenda("journee", "c-event-calendar-1", async (g, view) => {
  await view(1); const a = await g.at(EVALL, 1, 0.5, 0.8); await g.click(a); await g.wait(300); await g.record("journee"); await pull(g, a, [300, 0], "trace"); await pull(g, await g.at(EVENT, 0), [160, 0], "barre"); await pull(g, await g.at(EVENT, 0), [0, 260], "vers la grille");
  const n = await g.count(EVENT); await pull(g, await g.at(EVENT, n - 1), [0, -(await g.at(EVENT, n - 1))[1] + a[1]], "vers la journee");
});
const evKeys = agenda("clavier", "c-event-calendar-1", async (g) => {
  for (let i = 0; i < 24; i++) { await g.key("Tab"); await g.wait(150); await g.record(`tab ${i}`); } for (const [i, k] of ["Enter", " ", "Escape", "ArrowRight", "Delete", "Shift+Tab", "t", "w", "d", "m"].entries()) { await g.key(k); await g.wait(400); await g.record(`${k} ${i}`); }
});
const evSettings = agenda("reglages", "c-event-calendar-1", async (g, view) => {
  const tabs = slot("tabs-trigger"), box = slot("switch"), list = slot("select-trigger"), item = slot("select-item"), pop = slot("popover-trigger"), open = async () => { if (!(await g.count(tabs))) { await g.click(await g.at(pop)); await g.wait(600); } };
  const pick = async (name, rounds) => { const n = await g.count(list); await g.note(`${name} listes`, n); for (let k = 0; k < n; k++) for (const r of rounds) { await g.click(await g.at(list, k)); await g.wait(500); const m = await g.count(item); if (!m) break; await g.click(await g.at(item, r % m)); await g.wait(800); await g.record(`${name} ${k} ${r}`); } };
  const flip = async (name) => { const n = await g.count(box); await g.note(`${name} interrupteurs`, n); for (let k = 0; k < n; k++) for (const r of [0, 1]) { await g.click(await g.at(box, k)); await g.wait(500); await g.record(`${name} ${k} ${r}`); } };
  await open(); await g.record("reglages"); await flip("vue mois"); await pick("vue mois", [0, 2, 1]); await g.click(await g.at(tabs, (await g.count(tabs)) - 1)); await g.wait(400); await pick("region", [1, 3, 0]);
  await g.key("Escape"); await g.wait(500); await view(1); await open(); await flip("vue semaine"); await g.click(await g.at(tabs, 1)); await g.wait(400); await g.record("heures"); await pick("heures", [0, 1, 2]);
});
const evArabic = agenda("region", "c-event-calendar-1", async (g, view) => {
  const tabs = slot("tabs-trigger"), list = slot("select-trigger"), item = slot("select-item"); await g.click(await g.at(slot("popover-trigger"))); await g.wait(600); await g.click(await g.at(tabs, (await g.count(tabs)) - 1)); await g.wait(400); await g.click(await g.at(list, 0)); await g.wait(500); const n = await g.count(item); await g.note("langues", n); await g.key("Escape"); await g.wait(400);
  for (let i = 0; i < n; i++) { await g.click(await g.at(list, 0)); await g.wait(500); await g.click(await g.at(item, i)); await g.wait(700); await g.record(`langue ${i}`); } await g.key("Escape"); await g.wait(500); for (const i of [1, 2, 4]) { await view(i); await g.record(`vue ${i}`); }
});
const evAdd = (id, n) => agenda("ajoute", id, async (g) => {
  const add = slot("event-calendar-toolbar") + " button"; const m = await g.count(add); for (let k = 0; k < m; k++) { if (id === "c-event-calendar-1" && !k) continue; for (let i = 0; i < n; i++) { await g.click(await g.at(add, k)); await g.wait(600); await g.record(`bouton ${k} ${i}`); } }
});
const evResource = agenda("ressources", "c-event-calendar-2", async (g) => {
  await g.record("depart"); await g.wheel(await g.at(slot("scroll-area-viewport")), 0, -100); await g.wait(500); await g.move(await g.at(EVENT, 2)); await g.wait(900); await g.record("survol"); for (const [i, by] of [[0, [0, 60]], [1, [250, 0]], [4, [250, 45]], [6, [-260, -60]], [3, [900, 0]]]) await pull(g, await g.at(EVENT, i), by, `evenement ${i}`);
  for (const [i, dy] of [[0, -40], [1, 80], [5, -90]]) await pull(g, await g.at(EVGRIP, i), [0, dy], `poignee ${i}`); for (const i of [0, 2]) { const [x] = await g.at(EVCOL, i, 0.9), [, y] = await g.at(slot("scroll-area-viewport"), 0, 0.5, 0.9); await g.click([x, y]); await g.wait(300); await g.record(`creneau ${i}`); await pull(g, [x, y - 90], [0, 70], `trace ${i}`); }
  await g.click(await g.at(EVALL, 1)); await g.wait(300); await g.record("journee"); await pull(g, await g.at(EVALL, 1), [280, 0], "journee trace"); await g.wheel(await g.at(slot("scroll-area-viewport")), 0, 400); await g.wait(600); await g.record("molette"); await g.click(await g.at(slot("event-calendar-nav-next"))); await g.wait(600); await g.record("demain");
});
const evDialog = agenda("fenetre", "c-event-calendar-3", async (g) => {
  const pop = slot("dialog-content"), list = slot("select-trigger"), item = slot("select-item"); await g.click(await g.at(EVDAY, 16, 0.5, 0.8)); await g.wait(600); await g.record("nouveau"); await g.key("D", "e", "m", "o"); await g.wait(200); await g.record("titre"); const n = await g.count(pop + " button"); await g.note("boutons", n);
  for (let i = 1; i < 4; i++) { await g.click(await g.at(pop + " button", i)); await g.wait(200); await g.record(`couleur ${i}`); } await g.click(await g.at(slot("switch"))); await g.wait(300); await g.record("journee"); await g.click(await g.at(slot("switch"))); await g.wait(300);
  for (const [k, i] of [[0, 4], [1, 2]]) if (k < (await g.count(list))) { await g.click(await g.at(list, k)); await g.wait(500); await g.record(`liste ${k}`); await g.click(await g.at(item, i)); await g.wait(500); await g.record(`liste ${k} choisie`); }
  await g.click(await g.at(pop + " button", (await g.count(pop + " button")) - 2)); await g.wait(700); await g.record("enregistre"); await g.click(await g.at(EVENT, 1)); await g.wait(600); await g.record("modifie"); await g.key("Escape"); await g.wait(500); await g.record("ferme");
  await g.focus(EVENT, 0); await g.key("Enter"); await g.wait(600); await g.record("au clavier"); await g.click(await g.at(slot("dialog-footer") + " button", 0)); await g.wait(700); await g.record("supprime");
});
const evSpans = agenda("barres", "c-event-calendar-4", async (g) => {
  await g.record("depart"); for (const i of [0, 3, 5]) { await g.move(await g.at(EVENT, i)); await g.wait(1000); await g.record(`infobulle ${i}`); } for (const [i, by] of [[0, [170, 0]], [2, [0, 110]], [4, [-330, -90]], [6, [200, 90]]]) await pull(g, await g.at(EVENT, i, 0.4), by, `barre ${i}`);
  const n = await g.count(EVGRIP); await g.note("poignees", n); for (const [i, by] of [[0, [-170, 0]], [1, [170, 0]], [3, [0, 110]], [4, [500, 0]], [7, [-600, 0]]]) if (i < n) await pull(g, await g.at(EVGRIP, i), by, `poignee ${i}`);
});
const evBooking = agenda("rendez-vous", "c-event-calendar-5", async (g, view) => {
  await g.record("depart"); await g.move(await g.at(EVENT, 1)); await g.wait(900); await g.record("survol"); for (const [i, by] of [[0, [0, 60]], [1, [0, 45]], [2, [0, -400]]]) await pull(g, await g.at(EVENT, i), by, `rendez-vous ${i}`); for (const [i, dy] of [[0, -30], [3, 60]]) await pull(g, await g.at(EVGRIP, i), [0, dy], `poignee ${i}`);
  const [x] = await g.at(EVCOL, 0), [, y] = await g.at(slot("scroll-area-viewport"), 0, 0.5, 0.85); await g.click([x, y]); await g.wait(400); await g.record("creneau"); await pull(g, [x, y - 80], [0, 60], "trace"); await g.click(await g.at(ECVIEW)); await g.wait(400); const n = await g.count(EVOPT); await g.note("vues", n); await g.key("Escape"); await g.wait(300); for (let i = 0; i < n; i++) { await view(i); await g.record(`vue ${i}`); }
});

// ------------------------------------------------------------------ etiquettes du cascader
const CASCADER_CHIP = slot("cascader-chip"), CASCADER_CHIPS = slot("cascader-chips");
/** Le retrait a la souris et au clavier, puis l'ouverture depuis le cadre. Aucun exemple n'emploie ces etiquettes. */
const cascaderChips = {
  name: "cascader-etiquettes", on: () => false, fixtures: ["x-cascader-1", "x-cascader-2", "x-cascader-3"],
  async play(g) {
    await g.record("depart");
    const n = await g.count(CASCADER_CHIP);
    for (let i = 0; i < n; i++) { await g.open(); await g.click(await g.at(slot("cascader-chip-remove"), i)); await g.wait(300); await g.record(`retrait ${i + 1}`); }
    while (await g.count(CASCADER_CHIP)) { await g.click(await g.at(slot("cascader-chip-remove"), 0)); await g.wait(250); } await g.record("plus rien");
    await g.open(); await g.focus(CASCADER_CHIP, 0); await g.record("focus");
    for (const key of ["ArrowRight", "ArrowRight", "ArrowLeft", "Delete", "Backspace"]) { await g.key(key); await g.wait(250); await g.record(`clavier ${key}`); }
    await g.open(); await g.focus(CASCADER_CHIP, 0); await g.key("ArrowDown"); await g.wait(400); await g.record("fleche bas : ouvert"); await g.key("Escape"); await g.wait(400); await g.record("echap");
    await g.open(); await g.click(await g.at(CASCADER_CHIPS, 0, 0.97, 0.5)); await g.wait(400); await g.record("clic dans le cadre");
    for (let i = 0; i < 3; i++) { await g.click(await g.at(slot("cascader-item"), i)); await g.wait(350); await g.record(`ligne ${i + 1}`); }
    await g.click(FAR); await g.wait(400); await g.record("dehors");
  },
};

// ------------------------------------------------------------------ parties qu'aucun exemple n'emploie
const own2 = (name, fixtures, play) => ({ name, on: () => false, fixtures, play });
/** Evenement de deplacement natif, envoye a la ligne `row` a cette fraction de sa hauteur et a `x` pixels de son bord. */
const DRAG = `globalThis.dnd = (type, row, y = 0.5, x = 120) => { const el = document.querySelectorAll('[data-slot="tree-item"]')[row] ?? document.querySelector('[data-slot="tree"]'); const r = el.getBoundingClientRect(); const ev = new DragEvent(type, { bubbles: true, cancelable: true, clientX: r.left + x, clientY: r.top + r.height * y, dataTransfer: globalThis.dt ??= new DataTransfer() }); el.dispatchEvent(ev); return ev.defaultPrevented; }`;
const treeDrag = own2("arbre-deplacement", ["x-tree-1", "x-tree-2"], async (g) => {
  const act = (...a) => g.poke(`dnd(${a.map((x) => JSON.stringify(x)).join(", ")})`);
  const start = async () => { await g.open(); await g.poke(DRAG); };
  const spots = [[6, 0.1, 120], [6, 0.5, 120], [6, 0.9, 120], [0, 0.9, 120], [0, 0.1, 120], [1, 0.4, 120], [1, 0.6, 120], [4, 0.9, 120], [4, 0.9, 25], [4, 0.9, 5], [4, 0.2, 5], [7, 0.5, 120], [7, 0.95, 120]];
  for (const from of [5, 3, 0]) {
    await start(); await act("dragstart", from); await g.record(`pris ${from}`);
    for (const [i, [row, y, x]] of spots.entries()) { await act("dragenter", row); await act("dragover", row, y, x); await g.wait(60); await g.record(`pris ${from}, survol ${i}`); }
    await act("dragend", from); await g.wait(60); await g.record(`pris ${from}, lache dehors`);
    for (const [i, [row, y, x]] of spots.entries()) { await start(); await act("dragstart", from); await act("dragover", row, y, x); await act("drop", row, y, x); await act("dragend", from); await g.wait(400); await g.record(`pris ${from}, pose ${i}`); }
  }
  await start(); await act("dragstart", 1); await act("dragover", 5, 0.5); await g.wait(1000); await g.record("dossier ouvert par l'attente"); await act("dragleave", 5); await g.wait(300); await g.record("sorti"); await act("dragend", 1);
  await start(); await act("dragstart", 1); await act("dragover", 99); await act("drop", 99); await act("dragend", 1); await g.wait(400); await g.record("pose hors des lignes");
  await start(); await g.click(await g.at(BRANCH, 1)); await g.key("Ctrl+ArrowDown"); await g.click(await g.at(BRANCH, 3)); await g.wait(200); await act("dragstart", 3); await act("dragover", 6, 0.5); await act("drop", 6, 0.5); await act("dragend", 3); await g.wait(400); await g.record("apres une selection");
});
const treeDragKeys = own2("arbre-deplacement-clavier", ["x-tree-1", "x-tree-2"], async (g) => {
  const keys = async (list, name) => { for (const [i, k] of list.entries()) { await g.key(k); await g.wait(120); await g.record(`${name} : ${k} ${i}`); } await g.wait(300); await g.record(`${name} : fin`); };
  await keys(["Tab", "Ctrl+Shift+D", ...Array(5).fill("ArrowDown"), "Enter", "ArrowDown"], "premier");
  await g.open(); await keys(["Tab", "ArrowDown", "Ctrl+Shift+D", ...Array(9).fill("ArrowDown"), ...Array(11).fill("ArrowUp"), "Escape", "ArrowDown"], "deuxieme");
  await g.open(); await keys(["Tab", "End", "Ctrl+Shift+D", "ArrowUp", "ArrowUp", "ArrowUp", "Enter"], "dernier");
});
const ganttBars = own2("gantt-barres-seules", ["x-gantt-1"], async (g) => {
  await g.record("depart"); const n = await g.count(slot("gantt-bar"));
  for (let i = 0; i < n; i++) { await g.move(FAR); await g.wait(700); await g.move(await g.at(slot("gantt-bar"), i)); await g.wait(800); await g.record(`survol ${i}`); await g.click(await g.at(slot("gantt-bar"), i)); await g.wait(200); await g.record(`clic ${i}`); }
  await g.key("Tab"); await g.wait(200); await g.record("Tab");
});
const filterParts = own2("filtres-parties", ["x-filters-1"], async (g) => {
  await g.record("depart"); const button = "button"; const n = await g.count(button);
  for (let i = 0; i < n; i++) { await g.open(); await g.click(await g.at(button, i)); await g.wait(450); await g.record(`bouton ${i}`); await g.key("ArrowDown"); await g.wait(150); await g.key("Enter"); await g.wait(700); await g.record(`bouton ${i}, choisi`); await g.key("Escape"); await g.wait(450); await g.record(`bouton ${i}, echap`); }
  await g.open(); for (let i = 0; i < 12; i++) { await g.key("Tab"); await g.wait(80); await g.record(`Tab ${i}`); }
  await g.open(); await g.key("Tab"); for (const k of ["ArrowRight", "ArrowRight", "ArrowDown", "Alt+ArrowDown", "Delete"]) { await g.key(k); await g.wait(150); await g.record(k); }
});

const CASCADER_ITEM = slot("cascader-item"), CASCADER_TRIGGER = slot("cascader-trigger");
const cascaderFar = own2("cascader-distant", ["x-cascader-4"], async (g) => {
  const type = async (text) => { for (const k of text) await g.key(k); };
  await g.wait(400); await g.record("chemin resolu");
  await g.click(await g.at(CASCADER_TRIGGER)); await g.wait(60); await g.record("ouvert, en chargement"); await g.wait(600); await g.record("niveau charge");
  await g.key("Escape"); await g.wait(400); await g.click(await g.at("button", 1)); await g.wait(500); await g.record("autre source");
  await g.open(); await g.wait(300); await g.click(await g.at(CASCADER_TRIGGER)); await g.wait(600); await g.key("Backspace"); await g.wait(500); await g.record("premier niveau");
  await g.key("ArrowDown"); await g.wait(80); await g.key("ArrowDown"); await g.wait(80); await g.key("ArrowDown"); await g.wait(60); await g.record("trois fleches, rien de charge"); await g.wait(500); await g.record("prechargement de la troisieme"); await g.key("ArrowRight"); await g.wait(300); await g.record("troisieme ouverte");
  await type("ni"); await g.wait(120); await g.record("frappe, avant la demande"); await g.wait(130); await g.record("recherche partie"); await g.wait(400); await g.record("resultats");
  await type("c"); await g.wait(280); await g.record("recherche suivante partie"); await g.wait(400); await g.record("resultats suivants"); await g.key("ArrowDown"); await g.key("Enter"); await g.wait(500); await g.record("resultat choisi");
  await g.click(await g.at(CASCADER_TRIGGER)); await g.wait(600); await type("br"); await g.wait(700); await g.record("recherche en echec"); await g.click(await g.at(slot("cascader-retry"))); await g.wait(400); await g.record("nouvel essai"); await g.click(await g.at(CASCADER_ITEM)); await g.wait(500); await g.record("trouve apres l'echec");
  await g.click(await g.at(CASCADER_TRIGGER)); await g.wait(600); await type("zz"); await g.wait(700); await g.record("rien trouve"); await g.key("Backspace", "Backspace"); await g.wait(400); await g.record("texte efface");
});
const cascaderHover = own2("cascader-survol", ["x-cascader-5"], async (g) => {
  await g.record("depart"); await g.click(await g.at("input")); await g.key("Backspace"); await g.wait(300); await g.record("texte efface");
  for (const i of [3, 2, 1, 0]) { await g.move(await g.at(CASCADER_ITEM, i)); await g.wait(90); await g.record(`survol ${i}`, { shot: false }); await g.wait(350); await g.record(`repos ${i}`); }
  const n = await g.count(CASCADER_ITEM); for (let i = 0; i < n; i++) { await g.move(await g.at(CASCADER_ITEM, i)); await g.wait(350); await g.record(`suite ${i}`); const [x, y] = await g.at(CASCADER_ITEM, i); await g.move([x + 3, y]); await g.wait(60); await g.record(`suite ${i}, un peu plus loin`); }
  await g.open(); await g.click(await g.at("input")); await g.key("Backspace"); await g.wait(200); await g.move(await g.at(CASCADER_ITEM, 0)); await g.wait(60); await g.move(await g.at(CASCADER_ITEM, 1)); await g.wait(60); await g.move([1200, 800]); await g.wait(400); await g.record("traverse sans s'arreter");
});

export const SCENES = [cascaderFar, cascaderHover, treeDrag, treeDragKeys, ganttBars, filterParts, cascaderChips, evNav, evMonth, evDays, evWeek, evAllDay, evKeys, evSettings, evArabic, evAdd("c-event-calendar-1", 3), evAdd("c-event-calendar-2", 3), evAdd("c-event-calendar-3", 1), evAdd("c-event-calendar-4", 2), evAdd("c-event-calendar-5", 3), evResource, evDialog, evSpans, evBooking, ganttMove, ganttResize, ganttKeys, ganttTab, ganttNav, ganttDate, ganttZoom, ganttScroll, ganttPan, ganttSplit, ganttRows, ganttRowKeys, ganttCreate, ganttMenus, ganttChips, ganttSettings, ganttAdd("c-gantt-3", 4), ganttAdd("c-gantt-4", 5), ganttAdd("c-gantt-5", 3), ganttLinks, ganttPlan, routeWide, routeNarrow, routeEdge, orderMouse, orderMenu, orderKeys, reviewMouse, reviewKeys, fileSort, barToggle, barRail, barMenus, barSeek, barTree, barLoad, barNarrow, chatWheel, chatKeys, chatStream, chatSend, chatOpen, chatBefore, chatTurns, chatTouch, formMouse, formKeys, formTab, formText, formSkip, formClash, formBranch, formTouch, smileyMouse, smileyKeys, smileySeek, smileyTone, smileyTouch, smileyUse, dialType, dialPick, dialKeys, dialTouch, treeMouse, treeKeys, treeChecks, boardMouse, boardTour, boardLanes, boardKeys, boardTouch, boardSave, sortMouse, sortKeys, sortTouch, sortSave, sortSwitch, uploadPick, uploadDrop, uploadButtons, uploadFail, uploadSort, reelButtons, reelDrag, reelTouch, reelAutoplay, reelChanges, signMouse, signPen, signUse, filterAdd, filterDrag, filterKeys, filterBuild, filterPanel, guessKeys, guessPointer, guessTeams, guessServer, guessForm, hoursPointer, hoursKeys, hoursTyping, hoursOwn, colorPointer, colorKeys, colorFields, colorChips, colorCopy, colorTyping, colorOwn, sheetPointer, sheetKeys, sheetTyping, sheetClipboard, sheetMenu, sheetRows, sheetControls, gridVirtual, gridColumnDrag, gridRowDrag, gridHeads, gridPages, gridSelection, gridCells, gridWidths, gridTools, gridScroll, datePeriods, dateDays, dateTyping, dateLanguage, datePreset, codePointer, codeKeys, codeButtons, calendarDays, calendarKeys, calendarButtons, toastButtons, toastStack, toastSwipe, toastKeys, toastLife, sliderPointer, sliderKeys, scrolling, numbers, scrub, panels, codes, ratings, steps, spy, traces, own];
