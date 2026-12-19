// Parle au serveur MCP compile en stdio, comme le ferait un client, et affiche ses reponses.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { resolve } from "node:path";

const exe = resolve(import.meta.dirname, "../../target/debug/rustui-mcp" + (process.platform === "win32" ? ".exe" : ""));
const child = spawn(exe, { stdio: ["pipe", "pipe", "inherit"] });
const waiting = new Map();
createInterface({ input: child.stdout }).on("line", (line) => {
  const msg = JSON.parse(line);
  waiting.get(msg.id)?.(msg);
});
let next = 0;
const send = (msg) => child.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...msg }) + "\n");
const request = (method, params) =>
  new Promise((ok, ko) => {
    const id = ++next;
    const timer = setTimeout(() => ko(new Error(`pas de reponse : ${method}`)), 10_000);
    waiting.set(id, (msg) => (clearTimeout(timer), ok(msg)));
    send({ id, method, params });
  });

const init = await request("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "smoke", version: "0" } });
console.log("serveur :", JSON.stringify(init.result.serverInfo), init.result.protocolVersion);
send({ method: "notifications/initialized" });
const { result } = await request("tools/list", {});
console.log("outils :", result.tools.map((t) => t.name).join(", "));
const calls = [
  ["setup", {}],
  ["setup", { style: "inconnu" }],
  ["search", { query: "alert success", limit: 3 }],
  ["list", {}],
  ["list", { category: "alert" }],
  ["get_component", { name: "button", include_source: false }],
  ["get_example", { id: "c-alert-1" }],
  ["get_component", { name: "dropdown-menu", include_source: false }],
  ["get_component", { name: "Drawer", include_source: false }],
  ["get_example", { id: "c-combobox-1" }],
  ["get_example", { id: "c-popover-10" }],
  ["get_example", { id: "nexiste-pas" }],
];
for (const [name, args] of calls) {
  const { result, error } = await request("tools/call", { name, arguments: args });
  console.log(`\n=== ${name} ${JSON.stringify(args)}${result?.isError ? " [erreur]" : ""}`);
  console.log(error ? JSON.stringify(error) : result.content.map((c) => c.text).join("\n").slice(0, 900));
}
child.stdin.end();
