// Certains exemples React n'affichent leur contenu qu'apres le montage (headless-tree) : leur HTML serveur est vide.
// Leur reference est donc relevee dans Chrome, a rejouer apres oracle.mjs : node mounted.mjs "^c-tree-"
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { OUT, page_tools, serve, tab } from "./chrome.mjs";

const REFERENCE = join(import.meta.dirname, "../../target/parity/react.json");
const only = new RegExp(process.argv[2]), html = JSON.parse(readFileSync(REFERENCE, "utf8"));
const server = await serve(), { run, load, close } = await tab(String(page_tools));
const ids = Object.keys(html).filter((id) => only.test(id));
for (const id of ids) {
  await load(`${server.origin}/react#${id}`);
  await run("bench.settle()");
  // Le navigateur reecrit `0` en `0px` dans les styles.
  // Les textes voisins restent separes, et les identifiants de useId se reconnaissent, comme dans le HTML serveur.
  html[id] = (await run(`(() => {
    const root = document.body.querySelector(':scope > div[style="display: contents;"]').cloneNode(true);
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT), texts = [];
    while (walk.nextNode()) if (walk.currentNode.previousSibling?.nodeType === 3) texts.push(walk.currentNode);
    // Un bouton de menu n'annonce son etat qu'une fois monte, des deux cotes.
    root.querySelectorAll('[data-slot="dropdown-menu-trigger"]').forEach((el) => el.removeAttribute("aria-expanded"));
    texts.forEach((text) => text.before(document.createComment(" ")));
    return root.innerHTML;
  })()`)).replace(/"_r_/g, '"_R_').replace(/style="[^"]*"/g, (style) => style.replace(/(?<!--[\w-]+: *)\b0px/g, "0"));
}
await close();
server.close();
writeFileSync(REFERENCE, JSON.stringify(html, null, 1));
console.log(`${ids.length} references relevees dans ${OUT}`);
