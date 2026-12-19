// Complete le corpus : classes reelles melangees au hasard (graine fixe), resultat de reference du paquet cn.
import { readFileSync, writeFileSync } from "node:fs";
import { cn } from "cn";
const corpus = JSON.parse(readFileSync("../../target/parity/cn-corpus.json", "utf8"));
const classes = [...new Set(corpus.flatMap(([c]) => c.split(/\s+/)).filter(Boolean))].sort();
const extra = ["text-lg/7", "!text-lg/7", "leading-5", "text-sm", "-mt-2", "mt-4", "hover:focus:p-2", "focus:hover:p-4", "p-2!", "!p-4", "[color:red]", "[color:blue]", "bg-[url(x)]", "bg-[length:2px]", "border-[3px]", "border-(--x)", "bg-red-500/50", "@container/foo", "@container", "size-4", "w-1/2", "inset-x-0", "left-2", "before:*:p-1", "*:before:p-2"];
const pool = [...classes, ...extra, ...extra];
let seed = 42; const rnd = (n) => (seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff) % n;
const out = Array.from({ length: 6000 }, () => { const s = Array.from({ length: 14 }, () => pool[rnd(pool.length)]).join(" "); return [s, cn(s)]; });
writeFileSync("../../crates/rustui/tests/fixtures/cn-corpus.json", JSON.stringify([...corpus, ...out]));
console.log(classes.length, "classes distinctes,", corpus.length + out.length, "cas");
