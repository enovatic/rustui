// Traduit les sources TSX de ReUI (MIT) en composants et exemples Leptos.
//   node port.mjs components   -> crates/rustui/src/components/generated/*.rs
//   node port.mjs examples     -> crates/rustui-examples/src/generated/*.rs + manifest.json
// Toute forme non geree leve Unsupported : l'element est alors signale, jamais approxime.
import { createRequire } from "node:module";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import * as dyn from "./dynamic.mjs";
import { load } from "./upstream.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const ts = createRequire(join(ROOT, ".tools/oracle/package.json"))("typescript");
const K = ts.SyntaxKind;
const UP = join(ROOT, ".tools/upstream/reui");
const UI = join(UP, "registry/bases/base/ui");
const REUI = join(UP, "registry-reui/bases/base/reui");
const EXAMPLES = join(UP, "registry-reui/bases/base/components");

class Unsupported extends Error {}
const no = (why, node) => { throw new Unsupported(node ? `${why}: ${node.getText().replace(/\s+/g, " ").slice(0, 90)}` : why); };

const snake = (s) => s.replace(/([a-z0-9])([A-Z])/g, "$1_$2").replaceAll("-", "_").toLowerCase();
const pascal = (s) => s.split(/[-_\s]/).filter(Boolean).map((p) => p[0].toUpperCase() + p.slice(1)).join("");
const RUST_KW = new Set(["type", "loop", "move", "ref", "in", "for", "static", "const", "as", "box", "use"]);
const ident = (s) => { const n = snake(s); return RUST_KW.has(n) ? `${n}_` : n; };
const str = (s) => (/["\\]/.test(s) && !/"#|[\n\t\r]/.test(s) ? `r#"${s}"#` : quoted(s));
const quoted = (s) => `"${s.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/\n/g, "\\n").replace(/\t/g, "\\t")}"`;
const parseFile = (path, edit = (s) => s) => ts.createSourceFile(path, edit(readFileSync(path, "utf8")), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const strip = (n) => { while (n && (ts.isParenthesizedExpression(n) || ts.isAsExpression(n) || ts.isSatisfiesExpression?.(n))) n = n.expression; return n; };
const literal = (n) => (n = strip(n), ts.isStringLiteralLike(n) ? n.text : null);

// ---------------------------------------------------------------- attributs React -> HTML
const HTML_ATTR = {
  className: "class", htmlFor: "for", tabIndex: "tabindex", readOnly: "readonly", autoComplete: "autocomplete", autoFocus: "autofocus", spellCheck: "spellcheck", dateTime: "datetime",
  maxLength: "maxlength", minLength: "minlength", inputMode: "inputmode", colSpan: "colspan", rowSpan: "rowspan", srcSet: "srcset",
  crossOrigin: "crossorigin", strokeWidth: "stroke-width", strokeLinecap: "stroke-linecap", strokeLinejoin: "stroke-linejoin",
  strokeDasharray: "stroke-dasharray", strokeDashoffset: "stroke-dashoffset", stopColor: "stop-color", stopOpacity: "stop-opacity",
  fillRule: "fill-rule", clipRule: "clip-rule", clipPath: "clip-path", markerEnd: "marker-end", fillOpacity: "fill-opacity", strokeOpacity: "stroke-opacity", vectorEffect: "vector-effect",
};
const BOOL_ATTR = new Set(["disabled", "required", "readonly", "checked", "multiple", "hidden", "autofocus", "selected"]);
/** Valeur d'un attribut JSX ecrit sans valeur, telle que React la serialise. */
const bare = (k) => (/^(aria|data)-/.test(k) ? '"true"' : '""');
const VOID = new Set(["input", "img", "br", "hr", "circle", "path", "rect", "line", "polyline", "polygon", "ellipse", "stop", "source", "use"]);

/** Espaces JSX : lignes rognees, lignes vides supprimees, jointure par une espace. */
function jsxText(raw) {
  const lines = raw.split(/\r\n|\n|\r/);
  let last = 0;
  lines.forEach((l, i) => { if (/[^ \t]/.test(l)) last = i; });
  let out = "";
  lines.forEach((l, i) => {
    let t = l.replace(/\t/g, " ");
    if (i !== 0) t = t.replace(/^ +/, "");
    if (i !== lines.length - 1) t = t.replace(/ +$/, "");
    if (t) out += i !== last ? t + " " : t;
  });
  return out.replace(/&(#x[\da-f]+|#\d+|\w+);/gi, (m, e) => {
    if (e[0] === "#") return String.fromCodePoint(e[1] === "x" ? parseInt(e.slice(2), 16) : +e.slice(1));
    const v = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", copy: "©", rsquo: "’", lsquo: "‘", ldquo: "“", rdquo: "”", mdash: "—", ndash: "–", hellip: "…", middot: "·", bull: "•", times: "×", rarr: "→", larr: "←", trade: "™", reg: "®" }[e];
    return v ?? no(`entite ${m}`);
  });
}

const cssText = (obj) => obj.properties.map((p) => {
  const k = p.name.text ?? p.name.getText();
  const v = strip(p.initializer);
  const name = k.startsWith("--") ? k : k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
  if (ts.isStringLiteralLike(v)) return `${name}:${v.text}`;
  if (ts.isNumericLiteral(v)) return `${name}:${v.text}${k.startsWith("--") || /^(opacity|zIndex|flex|flexGrow|lineHeight|fontWeight|order)$/.test(k) || v.text === "0" ? "" : "px"}`;
  return no("style dynamique", p);
}).join(";");

// ---------------------------------------------------------------- catalogue des composants
/** API des composants ecrits a la main : props Rust (toute autre prop devient un attribut HTML). */
const MANUAL = JSON.parse(readFileSync(join(import.meta.dirname, "manual.json"), "utf8"));
const API = {}; // Nom -> { module, props: { nomJs: { rust, kind, enum } }, children }

// ---------------------------------------------------------------- generation des composants
/** Indente le corps d'un `view!` (une balise ou un texte par ligne) et regroupe les elements courts sur une ligne. */
function pretty(body) {
  const WIDTH = 110, out = [];
  let depth = 2, raw = false;
  for (const source of body.split("\n")) {
    if (raw) { out.push({ depth: null, text: source }); raw = !source.includes('"#'); continue; }
    const text = source.trim();
    if (!text) continue;
    const closes = /^<\//.test(text), opens = /^<\w/.test(text) && !/\/>$/.test(text) && !/<\/\w+>$/.test(text);
    if (closes) {
      depth--;
      const [open, child] = out.slice(-2);
      const joined = open && child && child.depth === depth + 1 && open.depth === depth && open.opens && !child.opens && !/^</.test(child.text) ? open.text + child.text + text
        : child && child.depth === depth && child.opens ? child.text + text : null;
      if (joined && joined.length + depth * 4 <= WIDTH) { out.length -= child.opens ? 1 : 2; out.push({ depth, text: joined }); continue; }
    }
    // Les blocs d'un gestionnaire ou d'une fermeture s'indentent comme du Rust.
    const braces = text.replace(/"(?:[^"\\]|\\.)*"/g, "").replace(/[^{}]/g, ""), back = braces.match(/^}*/)[0].length;
    const lead = text.startsWith("}") ? back : 0;
    depth -= lead;
    out.push({ depth, text, opens });
    depth += lead + braces.split("{").length - braces.split("}").length;
    if (opens) depth++;
    else if (/^[^<].*\/>$/.test(text)) depth--; // Fin d'une balise seule ouverte plus haut.
    raw = /r#"/.test(text) && !/"#/.test(text.slice(text.lastIndexOf('r#"') + 3));
  }
  if (process.env.PRETTY && depth !== 2) console.log(`indentation ${depth}`, out[0]?.text.slice(0, 80));
  return out.map((l) => (l.depth === null ? l.text : "    ".repeat(l.depth) + l.text)).join("\n");
}
// Composants qui ont un comportement dans le navigateur : les autres sont complets des le rendu HTML.
const LIVE = new Set(["Accordion", "AlertDialog", "AvatarImage", "Checkbox", "Collapsible", "Combobox", "Command", "ContextMenu", "Dialog", "Drawer", "DropdownMenu", "HoverCard", "InputGroupAddon", "InputOTP", "MenubarMenu", "NavigationMenu", "NumberField", "Popover", "ProgressLabel", "RadioGroup", "Rating", "ResizablePanelGroup", "ScrollArea", "Scrollspy", "Select", "Sheet", "Slider", "Stepper", "Switch", "Tabs", "Toggle", "ToggleGroup", "Tooltip", "TraceCollapsible"]);
const SOURCES = JSON.parse(readFileSync(join(import.meta.dirname, "sources.json"), "utf8"));

function classList(n) {
  n = strip(n);
  if (ts.isStringLiteralLike(n)) return n.text;
  if (ts.isArrayLiteralExpression(n)) return n.elements.map(classList).join(" ");
  return no("classes non litterales", n);
}

function readCva(decl) {
  const call = decl.initializer;
  const name = decl.name.text;
  const base = classList(call.arguments[0]);
  const cfg = call.arguments[1];
  const prefix = pascal(snake(name).replace(/_variants$/, ""));
  const out = { name, fn: snake(name), prefix, base, variants: {}, defaults: {} };
  for (const p of cfg?.properties ?? []) {
    const key = p.name.getText();
    if (key === "variants") {
      for (const v of p.initializer.properties) {
        const opts = strip(v.initializer).properties.map((o) => [o.name.text ?? o.name.getText(), classList(o.initializer)]);
        out.variants[v.name.text ?? v.name.getText()] = opts;
      }
    } else if (key === "defaultVariants") for (const v of p.initializer.properties) out.defaults[v.name.text ?? v.name.getText()] = v.initializer.getText().replace(/"/g, "");
    else no(`cva ${key}`, decl.name);
  }
  return out;
}

const variantName = (s) => { const p = pascal(s); return /^\d/.test(p) ? `N${p}` : p; };
const enumDecl = (name, opts, def, doc) =>
  `/// ${doc}\n#[derive(Clone, Copy, Debug, PartialEq, Eq${def ? ", Default" : ""})]\npub enum ${name} {\n${opts.map((o) => `${o === def ? "    #[default]\n" : ""}    ${variantName(o)},`).join("\n")}\n}\n\nimpl ${name} {\n    pub const ALL: &'static [Self] = &[${opts.map((o) => `Self::${variantName(o)}`).join(", ")}];\n\n    pub const fn as_str(self) -> &'static str {\n        match self {\n${opts.map((o) => `            Self::${variantName(o)} => ${str(o)},`).join("\n")}\n        }\n    }\n}\n`;

const isBoolVariant = (opts) => opts.every(([o]) => o === "true" || o === "false");
function cvaRust(c, enums) {
  const names = Object.keys(c.variants);
  for (const v of names) {
    if (isBoolVariant(c.variants[v])) continue;
    const opts = c.variants[v].map((o) => o[0]);
    enums.set(c.prefix + pascal(v), { opts, def: c.defaults[v] });
  }
  const args = names.map((v) => `${ident(v)}: Option<${isBoolVariant(c.variants[v]) ? "bool" : c.prefix + pascal(v)}>`).join(", ");
  const matches = names.map((v) => {
    if (isBoolVariant(c.variants[v])) {
      const o = Object.fromEntries(c.variants[v]);
      return `    let ${ident(v)} = if ${ident(v)}.unwrap_or(${c.defaults[v] === "true"}) { ${str(o.true ?? "")} } else { ${str(o.false ?? "")} };`;
    }
    const en = c.prefix + pascal(v);
    const val = c.defaults[v] !== undefined ? `${ident(v)}.unwrap_or_default()` : ident(v);
    const wrap = c.defaults[v] !== undefined ? (o) => `${en}::${variantName(o)}` : (o) => `Some(${en}::${variantName(o)})`;
    const rest = c.defaults[v] !== undefined ? "" : `\n        None => "",`;
    return `    let ${ident(v)} = match ${val} {\n${c.variants[v].map(([o, cls]) => `        ${wrap(o)} => ${str(cls)},`).join("\n")}${rest}\n    };`;
  }).join("\n");
  return `/// Classes de base et de variantes (équivalent de \`${c.name}\`), avant fusion.\npub fn ${c.fn}(${args}) -> String {\n${matches}\n    [${[str(c.base), ...names.map(ident)].join(", ")}].join(" ")\n}\n`;
}

/** Types des props : { nom: { kind: enum|bool|string|number, enum?, optional } } */
function propTypes(node, cvas, sf, comp, enums, out = {}) {
  if (!node) return out;
  if (ts.isIntersectionTypeNode(node)) { node.types.forEach((t) => propTypes(t, cvas, sf, comp, enums, out)); return out; }
  if (ts.isParenthesizedTypeNode(node)) return propTypes(node.type, cvas, sf, comp, enums, out);
  const members = (list) => list.forEach((m) => {
    if (!ts.isPropertySignature(m)) return;
    out[m.name.text ?? m.name.getText()] = typeKind(m.type, cvas, comp, m.name.getText(), enums);
  });
  if (ts.isTypeLiteralNode(node)) members(node.members);
  else if (ts.isTypeReferenceNode(node)) {
    const t = node.typeName.getText();
    if (t === "VariantProps") {
      const c = cvas[node.typeArguments[0].exprName.getText()] ?? no("cva importe", node);
      for (const v of Object.keys(c.variants)) out[v] = isBoolVariant(c.variants[v]) ? { kind: "bool" } : { kind: "enum", enum: c.prefix + pascal(v) };
    } else {
      const i = sf.statements.find((s) => (ts.isInterfaceDeclaration(s) || ts.isTypeAliasDeclaration(s)) && s.name.text === t);
      if (i && ts.isInterfaceDeclaration(i)) { members(i.members); for (const h of i.heritageClauses ?? []) h.types.forEach((x) => { if (/VariantProps/.test(x.getText())) no("heritage", x); }); }
      else if (i) propTypes(i.type, cvas, sf, comp, enums, out);
    }
  }
  return out;
}
function typeKind(t, cvas, comp, name, enums) {
  if (ts.isIndexedAccessTypeNode(t)) {
    const m = /VariantProps<typeof (\w+)>\["(\w+)"\]/.exec(t.getText());
    if (m && cvas[m[1]]) return { kind: "enum", enum: cvas[m[1]].prefix + pascal(m[2]) };
  }
  if (t.kind === K.BooleanKeyword) return { kind: "bool" };
  if (t.kind === K.StringKeyword) return { kind: "string" };
  if (t.kind === K.NumberKeyword) return { kind: "number" };
  if (ts.isUnionTypeNode(t) && t.types.every((x) => ts.isLiteralTypeNode(x) && ts.isStringLiteral(x.literal))) {
    const en = comp + pascal(name);
    if (!enums.has(en)) enums.set(en, { opts: t.types.map((x) => x.literal.text) });
    return { kind: "enum", enum: en };
  }
  return { kind: "other", text: t.getText() };
}

const RUST_TYPE = { enum: (p) => `MaybeProp<${p.enum}>`, bool: () => "MaybeProp<bool>", string: () => "MaybeProp<String>", number: () => "MaybeProp<f64>" };

function genComponent(fn, ctx) {
  const name = fn.name.text;
  const param = fn.parameters[0];
  if (!param || !ts.isObjectBindingPattern(param.name)) no("parametres", fn.name);
  const types = propTypes(param.type, ctx.cvas, ctx.sf, name, ctx.enums);
  let ownClass = false;
  const props = {}; let hasRender = false, spread = null, hasChildren = false;
  for (const e of param.name.elements) {
    const js = (e.propertyName ?? e.name).getText();
    if (e.dotDotDotToken) { spread = e.name.text; continue; }
    if (js === "className") { ownClass = true; continue; }
    if (js === "render") { hasRender = true; continue; }
    if (js === "children") { hasChildren = true; continue; }
    const t = types[js];
    if (!t || !RUST_TYPE[t.kind]) no(`prop ${js}`, e);
    const def = e.initializer && strip(e.initializer);
    const p = { ...t, rust: ident(js), js };
    if (def) {
      if (t.kind === "enum") { const en = ctx.enums.get(t.enum) ?? no("enum", e); if (!en.opts.includes(literal(def))) no("defaut", e); p.def = `${t.enum}::${variantName(literal(def))}`; }
      else if (t.kind === "bool") p.def = def.getText();
      else if (t.kind === "string") p.def = `${str(literal(def) ?? no("defaut", e))}.to_string()`;
      else p.def = Number(def.getText()).toFixed(1);
    }
    props[js] = p;
  }
  if (fn.body.statements.length !== 1 || !ts.isReturnStatement(fn.body.statements[0])) no("corps non trivial", fn.name);
  const ret = strip(fn.body.statements[0].expression);

  const get = (p) => (p.def ? `${p.rust}.get().unwrap_or(${p.def})` : `${p.rust}.get()`);
  const opt = (p) => (p.def ? `Some(${get(p)})` : get(p));
  const cond = (n) => {
    n = strip(n);
    if (ts.isIdentifier(n) && props[n.text]?.kind === "bool") return props[n.text].def ? get(props[n.text]) : `${get(props[n.text])}.unwrap_or(false)`;
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.EqualsEqualsEqualsToken) {
      const p = props[n.left.getText()];
      if (p?.kind === "enum") return `${opt(p)} == Some(${p.enum}::${variantName(literal(n.right))})`;
    }
    if (ts.isPrefixUnaryExpression(n) && n.operator === K.ExclamationToken) return `!(${cond(n.operand)})`;
    return no("condition", n);
  };
  const cnArg = (n) => {
    n = strip(n);
    if (ts.isStringLiteralLike(n)) return str(n.text);
    if (ts.isIdentifier(n) && n.text === "className") return "class.get().unwrap_or_default()";
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.AmpersandAmpersandToken) return `if ${cond(n.left)} { ${cnArg(n.right)} } else { "" }`;
    if (ts.isConditionalExpression(n)) return `if ${cond(n.condition)} { ${cnArg(n.whenTrue)} } else { ${cnArg(n.whenFalse)} }`;
    if (ts.isCallExpression(n) && ctx.cvas[n.expression.getText()]) {
      const c = ctx.cvas[n.expression.getText()];
      const given = {}; let cls = false;
      for (const a of n.arguments[0]?.properties ?? []) {
        const k = a.name.getText();
        if (k === "className") { cls = true; continue; }
        const v = ts.isShorthandPropertyAssignment(a) ? a.name : strip(a.initializer);
        given[k] = props[v.text] && !ts.isStringLiteralLike(v) ? opt(props[v.text]) : ts.isStringLiteralLike(v) ? `Some(${c.prefix}${pascal(k)}::${variantName(v.text)})` : no("argument cva", a);
      }
      ctx.uses.add(c.name);
      const call = `${c.fn}(${Object.keys(c.variants).map((v) => given[v] ?? "None").join(", ")})`;
      return cls ? [call, "class.get().unwrap_or_default()"] : call;
    }
    if (ts.isCallExpression(n) && n.expression.getText() === "cn") return n.arguments.flatMap(cnArg);
    return no("argument de cn", n);
  };
  const classExpr = (n) => {
    const a = [cnArg(n)].flat();
    if (a.length === 1 && a[0].startsWith('"')) return a[0];
    return `move || cn!(${a.join(", ")})`;
  };
  const attrExpr = (n) => {
    n = strip(n);
    if (ts.isStringLiteralLike(n)) return str(n.text);
    if (ts.isNumericLiteral(n)) return str(n.text);
    if (n.kind === K.TrueKeyword || n.kind === K.FalseKeyword) return str(n.getText());
    if (ts.isIdentifier(n) && props[n.text]) {
      const p = props[n.text];
      if (p.kind === "enum") return `move || ${opt(p)}.map(|v| v.as_str())`;
      if (p.kind === "bool" || p.kind === "number") return `move || ${opt(p)}.map(|v| v.to_string())`;
      return `move || ${opt(p)}`;
    }
    return no("attribut", n);
  };

  const uses = ctx.components;
  const jsx = (n, root) => {
    n = strip(n);
    if (ts.isJsxText(n)) { const t = jsxText(n.text); return t ? str(t) : ""; }
    if (ts.isJsxExpression(n)) {
      if (!n.expression) return "";
      const e = strip(n.expression);
      if (ts.isIdentifier(e) && e.text === "children") return "{children.map(|c| c())}";
      if (ts.isStringLiteralLike(e)) return str(e.text);
      return no("expression enfant", e);
    }
    if (!ts.isJsxElement(n) && !ts.isJsxSelfClosingElement(n)) no("noeud", n);
    const open = ts.isJsxElement(n) ? n.openingElement : n;
    const tag = open.tagName.getText();
    const isComp = /^[A-Z]/.test(tag);
    if (tag === "IconPlaceholder") return iconJsx(open, (x) => classExpr(x));
    if (isComp && !API[tag]) no(`composant ${tag}`);
    if (isComp) uses.add(tag);
    const attrs = []; let hasSlot = false, spreadHere = false;
    for (const a of open.attributes.properties) {
      if (ts.isJsxSpreadAttribute(a)) { if (a.expression.getText() !== spread) no("spread", a); if (!root) no("spread interne"); spreadHere = true; continue; }
      const k = a.name.getText(); const v = a.initializer ? (ts.isJsxExpression(a.initializer) ? a.initializer.expression : a.initializer) : null;
      if (k === "className") { attrs.push(isComp && classExpr(v).startsWith("move") ? `class=Signal::derive(${classExpr(v)})` : `class=${classExpr(v)}`); continue; }
      if (k === "data-slot" && root) { hasSlot = true; attrs.push(isComp ? `data_slot=data_slot` : `data-slot=data_slot`); ctx.slot = literal(v); continue; }
      if (k === "style") { attrs.push(`style=${str(cssText(strip(v)))}`); continue; }
      if (isComp) {
        const p = API[tag].props[k];
        if (k === "data-slot") attrs.push(`data_slot=${str(literal(v))}`);
        else if (p) {
          const e = v && strip(v);
          if (e && ts.isIdentifier(e) && props[e.text]) attrs.push(p.enum === props[e.text].enum && p.kind === props[e.text].kind ? `${p.rust}=${props[e.text].def ? `Signal::derive(move || ${get(props[e.text])})` : props[e.text].rust}` : no("prop transmise", a));
          else attrs.push(`${p.rust}=${propValue(p, v, a)}`);
        } else attrs.push(`attr:${HTML_ATTR[k] ?? k}=${v ? attrExpr(v) : bare(k)}`);
      } else attrs.push(`${HTML_ATTR[k] ?? k}=${v ? attrExpr(v) : bare(k)}`);
    }
    if (root && !hasSlot) ctx.slot = null;
    let kids = ts.isJsxElement(n) ? n.children.map((c) => jsx(c)).filter(Boolean).join("\n") : "";
    // `children` arrive par `{...props}` quand il n'est pas nomme.
    if (!kids && spreadHere && !hasChildren && !VOID.has(tag) && !(isComp && !API[tag].children)) { ctx.implicitChildren = true; kids = "{children.map(|c| c())}"; }
    if (root && spreadHere && !ownClass && !attrs.some((x) => x.startsWith("class="))) attrs.push(isComp ? "class=class" : "class=move || class.get()");
    // `for` est un mot-cle Rust : les libelles l'exposent en prop.
    if (root && spreadHere && (tag === "label" || API[tag]?.props.htmlFor)) {
      ctx.htmlFor = true;
      attrs.push(isComp ? "html_for=html_for" : "for=move || html_for.get()");
    }
    const a = attrs.length ? " " + attrs.join(" ") : "";
    return kids ? `<${tag}${a}>\n${kids}\n</${tag}>` : `<${tag}${a} />`;
  };

  ctx.slot = null; ctx.implicitChildren = false; ctx.htmlFor = false;
  let body;
  if (ts.isCallExpression(ret) && ret.expression.getText() === "useRender") {
    const o = Object.fromEntries(ret.arguments[0].properties.map((p) => [p.name.getText(), ts.isShorthandPropertyAssignment(p) ? p.name : p.initializer]));
    const merge = strip(o.props);
    const own = strip(merge.arguments[0]);
    if (!ts.isObjectLiteralExpression(own)) no("useRender props", own);
    const pairs = [];
    let cls = null;
    for (const p of own.properties) {
      const k = p.name.text ?? p.name.getText();
      if (k === "className") cls = classExpr(p.initializer);
      else if (k === "data-slot") ctx.slot = literal(p.initializer);
      else pairs.push(`(${str(HTML_ATTR[k] ?? k)}, Signal::derive(move || ${attrExpr(p.initializer).replace(/^move \|\| /, "")}.map(|v: &str| v.to_string())))`.replace(/Signal::derive\(move \|\| ("[^"]*")\.map.*$/, 'Signal::stored(Some($1.to_string())))'));
    }
    for (const p of o.state ? strip(o.state).properties : []) {
      const k = p.name.text ?? p.name.getText(); const v = ts.isShorthandPropertyAssignment(p) ? p.name : strip(p.initializer);
      if (k === "slot") { ctx.slot = literal(v); continue; }
      if (ts.isStringLiteralLike(v)) { pairs.push(`(${str(`data-${k}`)}, Signal::stored(Some(${str(v.text)}.to_string())))`); continue; }
      const pr = props[v.text] ?? no("etat", p);
      if (pr.kind === "enum") pairs.push(`(${str(`data-${k.toLowerCase()}`)}, Signal::derive(move || ${opt(pr)}.map(|v| v.as_str().to_string())))`);
      else if (pr.kind === "bool") pairs.push(`(${str(`data-${k.toLowerCase()}`)}, Signal::derive(move || ${opt(pr)}.unwrap_or(false).then(String::new)))`);
      else no("etat", p);
    }
    ctx.implicitChildren = true;
    body = `    render\n        .unwrap_or_else(As::${literal(o.defaultTagName)})\n        .slot(data_slot)\n        .class(Signal::derive(${cls.startsWith("move") ? cls : `move || ${cls}.to_string()`}))\n        .attrs([${pairs.join(", ")}])\n        .view(children)`;
    hasRender = true;
  } else body = `    view! {\n${jsx(ret, true)}\n    }`;

  const params = [`    #[prop(into, optional)] class: MaybeProp<String>,`];
  for (const p of Object.values(props)) params.push(`    #[prop(into, optional)] ${p.rust}: ${RUST_TYPE[p.kind](p)},`);
  if (hasRender) params.push(`    /// Remplace l'élément HTML rendu, par exemple \`As::a().attr("href", "/")\`.\n    #[prop(into, optional)] render: Option<As>,`);
  if (ctx.htmlFor) {
    params.push("    /// Identifiant du champ décrit par ce libellé.\n    #[prop(into, optional)] html_for: MaybeProp<String>,");
    props.htmlFor = { rust: "html_for", kind: "string" };
  }
  if (ctx.slot) params.push(`    #[prop(default = ${str(ctx.slot)})] data_slot: &'static str,`);
  const kids = hasChildren || ctx.implicitChildren;
  if (kids) params.push(`    #[prop(optional)] children: Option<Children>,`);
  API[name] = { module: ctx.module, children: kids, props: Object.fromEntries(Object.entries(props).map(([k, p]) => [k, { rust: p.rust, kind: p.kind, enum: p.enum }])), render: hasRender, slot: !!ctx.slot };
  return `#[component]\npub fn ${name}(\n${params.join("\n")}\n) -> impl IntoView {\n${body}\n}\n`;
}

/** Valeur d'une prop de composant, depuis un litteral JSX. */
function propValue(p, v, at) {
  if (!v) return p.kind === "bool" ? "true" : no("prop sans valeur", at);
  const e = strip(v);
  if (p.kind === "enum") return `${p.enum}::${variantName(literal(e) ?? no("enum dynamique", at))}`;
  if (p.kind === "string") return str(literal(e) ?? (ts.isNumericLiteral(e) ? e.text : no("texte dynamique", at)));
  if (p.kind === "bool") return e.kind === K.TrueKeyword ? "true" : e.kind === K.FalseKeyword ? "false" : no("booleen dynamique", at);
  if (p.kind === "number") {
    if (/^[\d\s./*+()-]+$/.test(e.getText())) return Number(eval(e.getText())).toString().replace(/^(-?\d+)$/, "$1.0");
    return no("nombre dynamique", at);
  }
  return no("prop", at);
}

const LUCIDE = new Set([...readFileSync(join(ROOT, "crates/rustui/src/icons/lucide.rs"), "utf8").matchAll(/^pub const (\w+):/gm)].map((m) => m[1]));
function iconJsx(open, cls) {
  let name = null; const rest = [];
  for (const a of open.attributes.properties) {
    if (ts.isJsxSpreadAttribute(a)) no("spread icone", a);
    const k = a.name.getText();
    if (["tabler", "hugeicons", "phosphor", "remixicon"].includes(k)) continue;
    const v = a.initializer ? (ts.isJsxExpression(a.initializer) ? strip(a.initializer.expression) : a.initializer) : null;
    if (k === "lucide") name = literal(v);
    else if (k === "className") rest.push(`class=${cls(v)}`);
    else if (k === "strokeWidth") rest.push(`stroke_width=${str(v.text ?? v.getText())}`);
    else rest.push(`attr:${HTML_ATTR[k] ?? k}=${v ? str(literal(v) ?? (ts.isNumericLiteral(v) || /^(true|false)$/.test(v.getText()) ? v.getText() : no("attribut icone", a))) : '"true"'}`);
  }
  // Lucide ne masque l'icone que si elle ne porte ni role, ni titre, ni attribut aria.
  if (rest.some((r) => /^attr:(aria-|role=|title=)/.test(r))) rest.unshift("decorative=false");
  if (!name) no("icone dynamique", open);
  // Icone retiree de Lucide 1.x (marques) : l'original n'affiche rien non plus.
  if (!LUCIDE.has(snake(name).toUpperCase())) return "";
  return `<Icon icon=lucide::${snake(name).toUpperCase()}${rest.length ? " " + rest.join(" ") : ""} />`;
}

function components() {
  const dir = join(ROOT, "crates/rustui/src/components/generated");
  rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const mods = [], skipped = [];
  for (const file of SOURCES) {
    // "shadcn-x" : version shadcn d'un composant que ReUI redefinit sous le meme nom.
    const twin = file.startsWith("shadcn-") ? file.slice(7) : null;
    const path = twin ? join(UI, `${twin}.tsx`) : existsSync(join(REUI, `${file}.tsx`)) ? join(REUI, `${file}.tsx`) : join(UI, `${file}.tsx`);
    const sf = parseFile(path, twin ? (s) => s.replace(new RegExp(`\\b${pascal(twin)}(?=[A-Z]|\\b)`, "g"), `Shadcn${pascal(twin)}`).replaceAll(`${twin}Variants`, `shadcn${pascal(twin)}Variants`) : undefined);
    const module = snake(file);
    const ctx = { sf, module, cvas: {}, enums: new Map(), components: new Set(), uses: new Set() };
    const parts = [];
    for (const s of sf.statements) if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations)
      if (d.initializer && ts.isCallExpression(d.initializer) && d.initializer.expression.getText() === "cva")
        try { const c = readCva(d); ctx.cvas[c.name] = c; parts.push(cvaRust(c, ctx.enums)); } catch (e) { if (!(e instanceof Unsupported)) throw e; skipped.push(`${file}: ${d.name.text}: ${e.message}`); }
    for (const s of sf.statements) if (ts.isFunctionDeclaration(s) && s.name && /^[A-Z]/.test(s.name.text)) {
      if (MANUAL[s.name.text]) continue;
      try { parts.push(genComponent(s, ctx)); } catch (e) { if (!(e instanceof Unsupported)) throw e; skipped.push(`${file}: ${s.name.text}: ${e.message}`); }
    }
    if (!parts.length) continue;
    const enums = [...ctx.enums].map(([n, e]) => enumDecl(n, e.opts, e.def, `Valeurs de \`${n}\`.`));
    const text = parts.join("\n");
    const others = [...ctx.components].filter((c) => API[c].module !== module).sort();
    const uses = [text.includes("cn!(") && "use crate::cn;", text.includes("As::") && "use crate::As;", text.includes("<Icon ") && "use crate::icons::{Icon, lucide};", others.length && `use super::super::{${others.join(", ")}};`, text.includes("view!") || text.includes("#[component]") ? "use leptos::prelude::*;" : ""].filter(Boolean).join("\n");
    writeFileSync(join(dir, `${module}.rs`), `// @generated par tools/codegen/port.mjs depuis ${path.replaceAll("\\", "/").split("/upstream/reui/")[1]} (MIT, Keenthemes Inc / shadcn). Ne pas modifier.\n${uses}\n\n${[...enums, text].join("\n")}`);
    mods.push(module);
  }
  writeFileSync(join(dir, "mod.rs"), `// @generated par tools/codegen/port.mjs. Ne pas modifier.\n${mods.sort().map((m) => `mod ${m};`).join("\n")}\n\n${mods.map((m) => `pub use ${m}::*;`).join("\n")}\n`);
  writeFileSync(join(import.meta.dirname, "api.json"), JSON.stringify(API, null, 1));
  console.log(`${Object.keys(API).length - Object.keys(MANUAL).length} composants generes ; ${skipped.length} a ecrire a la main`);
  skipped.forEach((s) => console.log("  -", s));
}

// ---------------------------------------------------------------- generation des exemples
/** Portee d'evaluation : constantes du module et parametres de rappel. */
class Scope {
  constructor(parent) { this.parent = parent; this.vars = new Map(); }
  get(k) { return this.vars.has(k) ? this.vars.get(k) : this.parent?.get(k); }
  has(k) { return this.vars.has(k) || !!this.parent?.has(k); }
  owner(k) { return this.vars.has(k) ? this : this.parent?.owner(k); }
}
/** Fragment de vue deja lie a sa portee. `lets` : etats propres a cette occurrence d'un composant local. */
class View { constructor(node, scope, lets = []) { this.node = node; this.scope = scope; this.lets = lets; } }
/** Fonction de l'exemple, avec sa portee. */
class Closure { constructor(node, scope) { this.node = node; this.scope = scope; } }
const { Cases, Dyn, Setter, State, isDyn } = dyn;
const isFn = (n) => ts.isArrowFunction(n) || ts.isFunctionExpression(n) || ts.isFunctionDeclaration(n);
const isJsx = (n) => ts.isJsxElement(n) || ts.isJsxSelfClosingElement(n) || ts.isJsxFragment(n);

function evaluate(n, s) {
  n = strip(n);
  if (ts.isNonNullExpression(n)) return evaluate(n.expression, s);
  if (ts.isStringLiteralLike(n)) return n.text;
  if (ts.isNumericLiteral(n)) return Number(n.text);
  if (n.kind === K.TrueKeyword) return true;
  if (n.kind === K.FalseKeyword) return false;
  if (n.kind === K.NullKeyword) return null;
  if (ts.isRegularExpressionLiteral(n)) { const [, body, flags] = /^\/(.*)\/(\w*)$/s.exec(n.text); return new RegExp(body, flags); }
  if (isJsx(n)) return new View(n, s);
  if (isFn(n)) return new Closure(n, s);
  if (ts.isNewExpression(n)) return create(n, s);
  if (ts.isIdentifier(n)) {
    if (n.text === "undefined") return undefined;
    if (n.text === "Infinity") return Infinity;
    return s.has(n.text) ? s.get(n.text) : no("identifiant externe", n);
  }
  if (ts.isArrayLiteralExpression(n)) return n.elements.flatMap((e) => (ts.isSpreadElement(e) ? evaluate(e.expression, s) : [evaluate(e, s)]));
  if (ts.isObjectLiteralExpression(n)) {
    const o = {};
    for (const p of n.properties) {
      if (ts.isPropertyAssignment(p)) o[ts.isComputedPropertyName(p.name) ? evaluate(p.name.expression, s) : p.name.text] = evaluate(p.initializer, s);
      else if (ts.isShorthandPropertyAssignment(p)) o[p.name.text] = evaluate(p.name, s);
      else if (ts.isMethodDeclaration(p)) o[p.name.text] = new Closure(p, s);
      else if (ts.isSpreadAssignment(p)) { const from = evaluate(p.expression, s); if (isDyn(from)) no("objet", p); Object.assign(o, from); }
      else no("objet", p);
    }
    return o;
  }
  if (ts.isTemplateExpression(n)) return dyn.template([n.head.text, ...n.templateSpans.flatMap((x) => { const v = evaluate(x.expression, s); return [isDyn(v) ? v : text(v, x), x.literal.text]; })], () => no("texte", n));
  if (ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n)) {
    const o = evaluate(n.expression, s);
    const k = ts.isPropertyAccessExpression(n) ? n.name.text : evaluate(n.argumentExpression, s);
    if (k instanceof Dyn && (Array.isArray(o) ? k.t === "num" : k.t === "str" && o && typeof o === "object")) {
      const keys = Object.keys(o);
      if (keys.length < 2 || keys.length > 40) no("acces dynamique", n);
      const at = (key) => (Array.isArray(o) ? Number(key) : key);
      return keys.slice(0, -1).reduceRight((rest, key) => dyn.pick(dyn.binary("===", k, at(key), () => no("acces", n)), () => o[key], () => rest), o[keys.at(-1)]);
    }
    if (isDyn(k)) no("acces dynamique", n);
    return dyn.map(o, (o) => member(o, k, n));
  }
  if (ts.isConditionalExpression(n)) return pick(evaluate(n.condition, s), () => evaluate(n.whenTrue, s), () => evaluate(n.whenFalse, s));
  if (ts.isPrefixUnaryExpression(n)) {
    const v = evaluate(n.operand, s);
    if (n.operator === K.ExclamationToken) return dyn.not(v);
    if (isDyn(v)) no("operateur", n);
    if (n.operator === K.MinusToken) return -v;
    no("operateur", n);
  }
  if (ts.isBinaryExpression(n)) {
    const op = n.operatorToken.getText();
    if (/^(\?\?|[-+*/])?=$/.test(op)) return write(n, op, s);
    const l = evaluate(n.left, s);
    if (op === "&&") return isDyn(l) ? and(l, () => evaluate(n.right, s)) : l ? evaluate(n.right, s) : l;
    if (op === "||") return isDyn(l) ? or(l, () => evaluate(n.right, s), n) : l ? l : evaluate(n.right, s);
    if (op === "??") return l instanceof Cases ? dyn.map(l, (x) => x ?? evaluate(n.right, s)) : isDyn(l) ? no("operateur", n) : l ?? evaluate(n.right, s);
    const r = evaluate(n.right, s);
    if (op === "in") return isDyn(l) || isDyn(r) || !r || typeof r !== "object" ? no("operateur", n) : l in r;
    if (isDyn(l) || isDyn(r)) return dyn.binary(op, l, r, () => no("operateur", n));
    const f = { "+": () => l + r, "-": () => l - r, "*": () => l * r, "/": () => l / r, "%": () => l % r, "===": () => l === r, "!==": () => l !== r, "<": () => l < r, ">": () => l > r, "<=": () => l <= r, ">=": () => l >= r }[op];
    return f ? f() : no("operateur", n);
  }
  if (ts.isCallExpression(n)) {
    const f = n.expression;
    if (ts.isPropertyAccessExpression(f)) {
      if (f.getText() === "Array.from") {
        const src = evaluate(n.arguments[0], s);
        return Array.from(Array.isArray(src) || src instanceof Map || src instanceof Set ? src : { length: src.length }, (v, i) => (n.arguments[1] ? call(n.arguments[1], [v, i], s) : v));
      }
      const table = /^Object\.(keys|values|entries|fromEntries)$/.exec(f.getText())?.[1];
      if (table) { const o = evaluate(n.arguments[0], s); return isDyn(o) || !o ? no("expression", n) : Object[table](o instanceof Map ? [...o] : o); }
      const math = /^Math\.(min|max|ceil|floor|round|abs)$/.exec(f.getText())?.[1];
      if (math) {
        const args = n.arguments.map((x) => evaluate(x, s));
        if (args.every((x) => typeof x === "number")) return Math[math](...args);
        const [d, bound] = args[0] instanceof Dyn ? args : [args[1], args[0]];
        if (!(d instanceof Dyn) || d.t !== "num" || !/^m/.test(math) || !Number.isInteger(bound)) no("expression", n);
        return new Dyn(`${d.p < 9 ? `(${d.code})` : d.code}.${math}(${bound})`, "num");
      }
      const o = evaluate(f.expression, s), m = f.name.text;
      if (o instanceof Cases) return dyn.map(o, (x) => (x == null && f.questionDotToken ? undefined : method(x, m, n, s)));
      return method(o, m, n, s);
    }
    if (f.getText() === "Boolean") { const v = evaluate(n.arguments[0], s); return isDyn(v) ? dyn.truth(v) : !!v; }
    if (f.getText() === "Number" || f.getText() === "parseInt") { const v = evaluate(n.arguments[0], s); if (!isDyn(v)) return f.getText() === "Number" ? Number(v) : parseInt(v, 10); no("expression", n); }
    if (f.getText() === "getFileType") { const v = evaluate(n.arguments[0], s); return v instanceof Dyn && v.t === "str" ? new Dyn(`get_file_type(&${v.code})`, "str") : isDyn(v) ? no("expression", n) : FILES.getFileType(v); }
    if (f.getText() === "getFileTypeCategory") { const v = evaluate(n.arguments[0], s); return v instanceof Dyn && v.t === "str" ? new Dyn(`get_file_type_category(&${v.code}).as_str()`, "str") : isDyn(v) ? no("expression", n) : FILES.getFileTypeCategory(v); }
    if (f.getText() === "String") return text(evaluate(n.arguments[0], s), n);
    if (f.getText() === "useComboboxAnchor" && lets) { lets.push("let anchor = use_combobox_anchor();"); return new Dyn("anchor", "anchor"); }
    if (f.getText() === "cn") return new Classes(n.arguments.map((x) => evaluate(x, s)));
    // Classes exportees par un composant, reprises sur un autre.
    if (f.getText() === "navigationMenuTriggerStyle" && !n.arguments.length) return new StyleOf("navigation_menu_trigger_style");
    if (/^(React\.)?useId$/.test(f.getText())) return `${current}-id`; // Le nom seul est deja l'ancre de l'exemple sur le site.
    if (/^(React\.)?(useCallback|useMemo)$/.test(f.getText())) {
      const inner = evaluate(n.arguments[0], s);
      return /Memo$/.test(f.getText()) ? apply(inner, [], n) : inner;
    }
    const fn = ts.isIdentifier(f) && s.has(f.text) ? s.get(f.text) : null;
    if (fn instanceof Closure) return apply(fn, n.arguments.map((x) => evaluate(x, s)), n);
  }
  return no("expression", n);
}
const ORIGIN = "registry-reui/bases/base/reui/";
const FILES = load(`${ORIGIN}file-type.tsx`);
/** Branches dynamiques en cours d'evaluation : rien ne doit y etre modifie, les deux cotes sont evalues. */
let branches = 0;
function pick(cond, yes, other) {
  if (!isDyn(cond)) return dyn.pick(cond, yes, other);
  branches++;
  try { return dyn.pick(cond, yes, other); } finally { branches--; }
}
function create(n, s) {
  const type = n.expression.getText(), args = (n.arguments ?? []).map((x) => evaluate(x, s));
  if (args.some(isDyn)) no("expression", n);
  if (type === "Map") return new Map(args[0]);
  if (type === "Set") return new Set(args[0]);
  if (type === "Intl.NumberFormat") return new Intl.NumberFormat(...args);
  if (type === "Intl.DateTimeFormat") return new Intl.DateTimeFormat(...args);
  // Un instant ecrit en entier ne depend ni du jour ni du fuseau.
  if (type === "Date" && typeof args[0] === "string" && /^\d{4}-\d\d-\d\d(T[\d:.]+Z)?$/.test(args[0])) return new Date(args[0]);
  return no("expression", n);
}
/** Affectation a une variable ou a un champ, pendant l'evaluation. */
function write(n, op, s) {
  if (branches) no("affectation", n);
  const to = strip(n.left), value = evaluate(n.right, s);
  const next = (old) => (op === "=" ? value : op === "??=" ? old ?? value : isDyn(old) || isDyn(value) ? no("affectation", n) : { "+=": () => old + value, "-=": () => old - value, "*=": () => old * value, "/=": () => old / value }[op]());
  if (ts.isIdentifier(to)) { const at = s.owner(to.text) ?? no("affectation", n); at.vars.set(to.text, next(at.vars.get(to.text))); return at.vars.get(to.text); }
  if (!ts.isPropertyAccessExpression(to) && !ts.isElementAccessExpression(to)) no("affectation", n);
  const o = evaluate(to.expression, s), k = ts.isPropertyAccessExpression(to) ? to.name.text : evaluate(to.argumentExpression, s);
  if (!o || typeof o !== "object" || isDyn(o) || isDyn(k)) no("affectation", n);
  return (o[k] = next(o[k]));
}
const member = (o, k, n) => {
  if (o instanceof Map || o instanceof Set) return k === "size" ? o.size : no("methode", n);
  if (o == null) { if (n.questionDotToken) return undefined; no("acces", n); }
  if (o instanceof Dyn) {
    if (k === "length" && o.t === "str") return new Dyn(`${o.code}.encode_utf16().count() as i32`, "num", 5);
    if (o.t === "values" && k === "length") return new Dyn(`${o.code}.len()`, "num");
    if (o.t === "values" && k === 0) return new Dyn(`${o.code}.first()`, "str");
    if (o.t === "ref" && k === "current") return new Dyn(o.code, "element");
    if (o.t === "event" && k === "key") return new Dyn("ev.key()", "str");
    if (o.t === "event" && k === "target") return new Dyn(o.code, "target");
    if (o.t === "target" && k === "value") return new Dyn("event_target_value(&ev)", "str");
    return no("acces dynamique", n);
  }
  if (typeof o === "string" || Array.isArray(o)) return k === "length" || typeof k === "number" ? o[k] : no("methode", n);
  return Object.hasOwn(o, k) ? o[k] : undefined;
};
const and = (l, right) => pick(l, right, () => false);
function or(l, right, n) {
  if (l instanceof Cases) return dyn.map(l, (x) => (isDyn(x) ? or(x, right, n) : x || right()));
  if (l.t !== "bool") no("operateur", n);
  const r = dyn.truth(right());
  return typeof r === "boolean" ? r || l : dyn.truth(dyn.pick(l, () => true, () => r));
}
function method(o, m, n, s) {
      if (o instanceof Dyn) {
        if (o.t === "str" && ["toUpperCase", "toLowerCase", "trim"].includes(m)) return new Dyn(`${o.code}.${{ toUpperCase: "to_uppercase", toLowerCase: "to_lowercase", trim: "trim" }[m]}()${m === "trim" ? ".to_string()" : ""}`, "str");
        if (o.t === "values" && m === "map") { const each = evaluate(n.arguments[0], s); if (each instanceof Closure) return new Each(each); }
        return no("methode dynamique", n);
      }
      if (o instanceof Map || o instanceof Set || o instanceof RegExp || o instanceof Intl.NumberFormat || o instanceof Intl.DateTimeFormat) {
        const args = n.arguments.map((x) => evaluate(x, s));
        if (args.some(isDyn) || !["get", "has", "set", "add", "delete", "test", "format", "keys", "values", "entries"].includes(m)) no("expression", n);
        if (branches && ["set", "add", "delete"].includes(m)) no("affectation", n);
        const out = o[m](...args);
        return ["keys", "values", "entries"].includes(m) ? [...out] : out;
      }
      if (Array.isArray(o) && ["reduce", "forEach", "push", "pop", "unshift", "at", "concat", "reverse", "toReversed", "sort", "toSorted", "keys", "entries", "flat"].includes(m)) {
        const args = n.arguments.map((x) => evaluate(x, s));
        if (branches && ["push", "pop", "unshift", "sort", "reverse"].includes(m)) no("affectation", n);
        if (m === "reduce") return args.length > 1 ? o.reduce((sum, v, i) => apply(args[0], [sum, v, i, o], n), args[1]) : o.reduce((sum, v, i) => apply(args[0], [sum, v, i, o], n));
        if (m === "forEach") return void o.forEach((v, i) => apply(args[0], [v, i, o], n));
        if (args[0] instanceof Closure) return o[m]((a, b) => { const r = apply(args[0], [a, b], n); return isDyn(r) ? no("methode dynamique", n) : r; });
        const out = o[m](...args);
        return ["keys", "entries"].includes(m) ? [...out] : out;
      }
      if (Array.isArray(o) && ["map", "filter", "slice", "join", "some", "every", "find", "findIndex", "indexOf", "includes", "flatMap"].includes(m)) {
        const args = n.arguments.map((x) => evaluate(x, s));
        if (!(args[0] instanceof Closure)) return args.some(isDyn) ? m === "includes" && o.every((x) => typeof x !== "object") ? o.reduceRight((rest, x) => dyn.truth(dyn.pick(dyn.binary("===", args[0], x, () => no("expression", n)), () => true, () => rest)), false) : no("methode dynamique", n) : o[m](...args);
        const results = o.map((v, i) => apply(args[0], [v, i, o], n));
        if (m === "map") return results;
        if (m === "flatMap") return results.flat();
        if (!results.some(isDyn)) return o[m]((_, i) => results[i]);
        if (m === "find") return o.reduceRight((rest, v, i) => pick(results[i], () => v, () => rest), undefined);
        if (m === "findIndex") return o.reduceRight((rest, _, i) => dyn.pick(results[i], () => i, () => rest), -1);
        if (m === "some" || m === "every") return results.reduceRight((rest, r) => dyn.truth(m === "some" ? dyn.pick(r, () => true, () => rest) : dyn.pick(r, () => rest, () => false)), m === "every");
        return no("liste dynamique", n);
      }
      if (typeof o === "string" && ["toUpperCase", "toLowerCase", "charAt", "slice", "split", "replace", "replaceAll", "trim", "padStart", "padEnd", "includes", "startsWith", "endsWith", "at", "indexOf", "lastIndexOf", "repeat", "concat", "substring"].includes(m)) {
        const args = n.arguments.map((x) => evaluate(x, s));
        return args.some((x) => isDyn(x) || x instanceof Closure) ? no("methode dynamique", n) : o[m](...args);
      }
      if (typeof o === "number" && ["toFixed", "toString"].includes(m)) return o[m](...n.arguments.map((x) => evaluate(x, s)));
      // Le poste qui traduit peut avoir une autre langue que l'anglais des exemples.
      if (typeof o === "number" && m === "toLocaleString") return o.toLocaleString(...(n.arguments.length ? n.arguments.map((x) => evaluate(x, s)) : ["en-US"]));
      return no("expression", n);
}
/** Rendu repete pour chaque valeur choisie. */
class Each { constructor(fn) { this.fn = fn; } }
class StyleOf { constructor(name) { this.name = name; } }
/** Appel a cn() : conserve tel quel dans le code genere. */
class Classes { constructor(parts) { this.parts = parts.flat(Infinity).filter(Boolean); if (this.parts.some((p) => !isDyn(p) && typeof p !== "string")) no("argument de cn"); } }
const text = (v, at) => (typeof v === "string" || typeof v === "number" || typeof v === "boolean" ? String(v) : no("texte", at));

const call = (fn, args, parent) => apply(evaluate(fn, parent), args, fn);
function apply(fn, args, at) {
  if (!(fn instanceof Closure)) no("fonction", at);
  return run(fn, enter(fn, args));
}
function enter(fn, args) {
  const s = new Scope(fn.scope);
  fn.node.parameters.forEach((p, i) => bind(p.name, args[i] === undefined && p.initializer ? evaluate(p.initializer, s) : args[i], s));
  return s;
}
const run = (fn, s) => (ts.isBlock(fn.node.body) ? body(fn.node.body.statements, s) : evaluate(fn.node.body, s));
const block = (st) => (!st ? [] : ts.isBlock(st) ? [...st.statements] : [st]);
/** En React, un gestionnaire lit l'etat d'avant le geste : une ecriture qui lit un signal passe avant celle qui le change. */
function readFirst(lines) {
  const out = [];
  for (const line of lines) {
    const arg = line.match(/^\w+\.set\(([\s\S]*)\);$/)?.[1];
    const at = arg ? out.findIndex((l) => { const name = l.match(/^(\w+)\.set\(/)?.[1]; return name && new RegExp(`\\b${name}\\.get\\(\\)`).test(arg); }) : -1;
    if (at < 0) out.push(line); else out.splice(at, 0, line);
  }
  return out;
}
/** Resultat d'une suite d'instructions ; un `if` dynamique donne une valeur a plusieurs branches. */
function body(statements, s) {
  for (const [i, st] of statements.entries()) {
    if (ts.isReturnStatement(st)) return st.expression ? evaluate(st.expression, s) : undefined;
    if (ts.isIfStatement(st)) {
      const rest = statements.slice(i + 1);
      const when = evaluate(st.expression, s);
      const ends = (b) => block(b).some((x) => ts.isReturnStatement(x) || ts.isIfStatement(x) && (ends(x.thenStatement) || ends(x.elseStatement)));
      if (!isDyn(when) && !ends(st.thenStatement) && !ends(st.elseStatement)) { body(when ? block(st.thenStatement) : block(st.elseStatement), new Scope(s)); continue; }
      return pick(when, () => body([...block(st.thenStatement), ...rest], new Scope(s)), () => body([...block(st.elseStatement), ...rest], new Scope(s)));
    }
    if (ts.isSwitchStatement(st)) {
      const on = evaluate(st.expression, s), cases = st.caseBlock.clauses;
      if (isDyn(on)) no("instruction", st);
      const exact = cases.findIndex((c) => ts.isCaseClause(c) && evaluate(c.expression, s) === on);
      const from = exact >= 0 ? exact : cases.findIndex(ts.isDefaultClause);
      const run = from < 0 ? [] : cases.slice(from).flatMap((c) => [...c.statements]), end = run.findIndex(ts.isBreakStatement);
      return body([...(end < 0 ? run : run.slice(0, end)), ...statements.slice(i + 1)], new Scope(s));
    }
    if (ts.isForOfStatement(st)) {
      const source = evaluate(st.expression, s), list = source instanceof Map || source instanceof Set ? [...source] : Array.isArray(source) ? source : no("instruction", st);
      if (/\b(return|break|continue)\b/.test(st.statement.getText())) no("instruction", st);
      for (const item of list) { const inner = new Scope(s); bind(st.initializer.declarations[0].name, item, inner); body(block(st.statement), inner); }
      continue;
    }
    if (ts.isExpressionStatement(st)) { statement(strip(st.expression), s); continue; }
    declare(st, s);
  }
  return undefined;
}
/** Le code d'origine rappelle l'onglet choisi dans la partie visible d'une rangee qui defile. */
const REVEAL = "useEffect(() => { const row = REF.current if (!row) return const reveal = (tab: Element | null) => { if (!tab) return const box = row.getBoundingClientRect() const { left, right } = tab.getBoundingClientRect() if (left < box.left || right > box.right) { row.scrollLeft += (left + right - box.left - box.right) / 2 } } const onFocus = (event: FocusEvent) => reveal((event.target as Element).closest('[role=\"tab\"]')) const observer = new ResizeObserver(() => reveal(row.querySelector('[aria-selected=\"true\"]')) ) observer.observe(row) row.addEventListener(\"focusin\", onFocus) return () => { observer.disconnect() row.removeEventListener(\"focusin\", onFocus) } }, [STATE])";
/** Instruction qui n'est ni une declaration ni un retour : effet de bord sur des valeurs, ou effet connu. */
function statement(n, s) {
  const effect = ts.isCallExpression(n) && /^(React\.)?useEffect$/.test(n.expression.getText());
  if (!effect) return /^set[A-Z]|\.focus\(/.test(n.getText()) ? no("instruction", n) : void evaluate(n, s);
  const text = n.getText().replace(/\/\/.*$/gm, "").replace(/\/\*[\s\S]*?\*\//g, "").replace(/\s+/g, " ");
  const [, row, state] = /const row = (\w+)\.current[\s\S]*\[(\w+)\]\)$/.exec(text) ?? [];
  if (!row || text !== REVEAL.replace("REF", row).replace("STATE", state)) no("instruction", n);
  const on = s.get(state);
  if (!(on instanceof Dyn) || !/^\w+\.get\(\)$/.test(on.code)) no("instruction", n);
  lets.push(`keep_tab_in_view(${s.get(row).code}, ${on.code.slice(0, -6)});`);
}
function bind(name, value, s) {
  if (ts.isIdentifier(name)) return void s.vars.set(name.text, value);
  if (ts.isArrayBindingPattern(name) && Array.isArray(value)) return void name.elements.forEach((e, i) => { if (!ts.isOmittedExpression(e)) bind(e.name, e.dotDotDotToken ? value.slice(i) : value[i] === undefined && e.initializer ? evaluate(e.initializer, s) : value[i], s); });
  if (!ts.isObjectBindingPattern(name) || isDyn(value) && !(value instanceof Cases)) no("destructuration", name);
  for (const e of name.elements) {
    if (e.dotDotDotToken) {
      if (isDyn(value)) no("reste", e);
      const taken = new Set(name.elements.filter((x) => x !== e).map((x) => (x.propertyName ?? x.name).text));
      s.vars.set(e.name.text, Object.fromEntries(Object.entries(value).filter(([k]) => !taken.has(k))));
      continue;
    }
    const v = dyn.map(value, (x) => x[(e.propertyName ?? e.name).text]);
    bind(e.name, v === undefined && e.initializer ? evaluate(e.initializer, s) : v, s);
  }
}
function declare(st, s) {
  if (ts.isInterfaceDeclaration(st) || ts.isTypeAliasDeclaration(st)) return;
  if (ts.isFunctionDeclaration(st)) return void s.vars.set(st.name.text, new Closure(st, s));
  if (!ts.isVariableStatement(st)) no("instruction", st);
  // Evaluation paresseuse des echecs : une constante inutilisable ne bloque que si elle sert.
  for (const d of st.declarationList.declarations) {
    const hook = d.initializer && /^(?:React\.)?(useState|useCopyToClipboard)\b/.exec(strip(d.initializer).getText())?.[1];
    if (hook === "useState") state(d, s);
    else if (hook) clipboard(d, s);
    else if (!d.initializer) s.vars.set(d.name.text, undefined);
    else if (reference(d, s)) continue;
    else bind(d.name, evaluate(d.initializer, s), s);
  }
}

/** Identifiant de l'exemple en cours, et etats declares par le composant en cours. */
let current = "", lets = null;
/** Composants utilises par l'exemple en cours, pour le code ecrit hors de sa vue. */
let inUse = new Set();
/** `const x = useRef<HTMLButtonElement>(null)` : une reference vers l'element rendu. */
function reference(d, s) {
  const tag = /^(?:React\.)?useRef<HTML(Button|Div|Input)Element(?: \| null)?>\(null\)$/.exec(strip(d.initializer)?.getText() ?? "")?.[1];
  if (!tag || !lets) return false;
  const rust = ident(d.name.text);
  lets.push(`let ${rust} = NodeRef::<leptos::html::${tag}>::new();`);
  s.vars.set(d.name.text, new Dyn(rust, "ref"));
  return true;
}
/** `const { isCopied, copyToClipboard } = useCopyToClipboard({ timeout })` */
function clipboard(d, s) {
  const options = strip(d.initializer).arguments[0], { timeout = 2000, ...rest } = options ? evaluate(options, s) : {};
  if (Object.keys(rest).length || !lets) no("presse-papiers", d);
  lets.push(`let clipboard = use_clipboard(Duration::from_millis(${timeout}));`);
  const known = { isCopied: new Dyn("clipboard.copied()", "bool"), copyToClipboard: new Native((x, at) => `clipboard.copy(${x instanceof Dyn && x.t === "str" ? x.code : str(text(x, at))});`) };
  for (const e of d.name.elements) s.vars.set(e.name.text, known[(e.propertyName ?? e.name).text] ?? no("presse-papiers", d));
}
/** Fonction fournie par la bibliotheque : donne l'instruction Rust de l'appel. */
class Native { constructor(call) { this.call = call; } }
/** `const [x, setX] = useState(…)` : un signal, ou un par champ pour un objet. */
function state(d, s) {
  const init = strip(d.initializer);
  if (!ts.isCallExpression(init) || !/^(React\.)?useState$/.test(init.expression.getText()) || !lets) no("destructuration", d);
  const [read, write] = d.name.elements.map((e) => e.name?.text);
  let value = init.arguments[0] ? evaluate(init.arguments[0], s) : undefined;
  if (value instanceof Closure) value = apply(value, [], d);
  const type = init.typeArguments?.[0]?.getText() ?? "";
  const one = (name, v) => {
    const nullable = v == null || /\bnull\b|undefined/.test(type);
    const base = typeof v === "boolean" ? "bool" : typeof v === "number" && Number.isInteger(v) ? "num" : typeof v === "string" ? "str" : v == null && /number/.test(type) ? "num" : v == null && /string|"/.test(type) ? "str" : no("etat", d);
    const t = nullable ? `o${base}` : base;
    if (t === "obool") no("etat", d);
    const rust = ident(name);
    lets.push(`let ${rust} = RwSignal::new(${v == null ? `None::<${base === "str" ? "String" : "i32"}>` : dyn.stored(v, t, () => no("etat", d))});`);
    return new State(rust, t);
  };
  const plain = value && typeof value === "object" && !Array.isArray(value) && !(value instanceof View);
  // Un objet choisi dans une liste : l'etat retient sa cle.
  const picks = plain && /\bnull\b/.test(type) ? pickerOf(d, read, s) : null;
  if (picks) value = picks(value);
  else if (plain && Object.values(value).every((v) => /^(boolean|number|string)$/.test(typeof v))) {
    const fields = Object.fromEntries(Object.entries(value).map(([k, v]) => [k, one(`${read}_${k}`, v)]));
    bind(d.name.elements[0].name, Object.fromEntries(Object.entries(fields).map(([k, f]) => [k, f.read])), s);
    if (write) s.vars.set(write, new Setter(fields));
    return;
  }
  const signal = one(read, value);
  s.vars.set(read, signal.read);
  if (write) s.vars.set(write, new Setter(signal));
}
/** Cle des valeurs de la liste de choix pilotee par l'etat `name`. */
function pickerOf(at, name, s) {
  let found = null;
  const prop = (open, key) => open.attributes.properties.find((a) => ts.isJsxAttribute(a) && a.name.getText() === key)?.initializer?.expression;
  (function visit(n) {
    if (ts.isJsxOpeningElement(n) && PICKERS.has(n.tagName.getText()) && prop(n, "value")?.getText() === name) found = n;
    else ts.forEachChild(n, visit);
  })(at.getSourceFile());
  if (!found) return null;
  const key = prop(found, "itemToStringValue"), fn = key ? evaluate(key, s) : null;
  return (v) => (fn ? text(apply(fn, [v], at), at) : choiceKey(v, at));
}

// ---------------------------------------------------------------- gestionnaires d'evenements
/** Instructions Rust equivalentes au corps d'un gestionnaire. */
function actions(statements, s) {
  const out = [];
  for (const [i, st] of statements.entries()) {
    if (ts.isReturnStatement(st)) { if (st.expression) out.push(...action(strip(st.expression), s)); return out; }
    if (ts.isIfStatement(st)) {
      const c = dyn.truth(evaluate(st.expression, s));
      const ends = (b) => block(b).some(ts.isReturnStatement);
      const rest = statements.slice(i + 1);
      const yes = () => actions([...block(st.thenStatement), ...(ends(st.thenStatement) ? [] : [])], new Scope(s));
      const no_ = () => actions(block(st.elseStatement), new Scope(s));
      if (typeof c === "boolean") { out.push(...(c ? yes() : no_())); if (c && ends(st.thenStatement)) return out; continue; }
      const other = ends(st.thenStatement) ? [...no_(), ...actions(rest, s)] : no_();
      const bloc = (l) => ((l = readFirst(l)).length > 1 ? `{\n${l.join("\n")}\n}` : `{ ${l.join("")} }`); out.push(`if ${c.code} ${bloc(yes())}${other.length ? ` else ${bloc(other)}` : ""}`);
      if (ends(st.thenStatement)) return out;
      continue;
    }
    if (ts.isExpressionStatement(st)) out.push(...action(strip(st.expression), s));
    else declare(st, s);
  }
  return out;
}
function action(n, s) {
  if (ts.isVoidExpression(n)) no("instruction", n);
  if (!ts.isCallExpression(n)) no("instruction", n);
  const f = n.expression;
  if (ts.isIdentifier(f) && s.has(f.text) && s.get(f.text) === TOAST) return [notification("", n, s)];
  if (ts.isPropertyAccessExpression(f)) {
    const on = evaluate(f.expression, s);
    if (on === TOAST) return [notification(f.name.text, n, s)];
    const name = { preventDefault: "prevent_default", stopPropagation: "stop_propagation" }[f.name.text];
    if (on instanceof Dyn && on.t === "event" && name) return [`ev.${name}();`];
    if (on instanceof Dyn && on.t === "element" && f.name.text === "focus") return [`let _ = ${on.code}.get_untracked().map(|el| el.focus());`];
    no("instruction", n);
  }
  const fn = evaluate(f, s);
  if (fn instanceof Setter) return assign(fn.state, n.arguments[0], s, n);
  if (fn instanceof Native) return [fn.call(evaluate(n.arguments[0], s), n)];
  if (fn instanceof Closure) {
    // Une valeur calculee d'apres l'etat est lue une fois : la fonction peut changer cet etat avant de la relire.
    const before = [];
    const args = n.arguments.map((x, i) => {
      const v = evaluate(x, s), name = fn.node.parameters[i]?.name;
      if (!(v instanceof Dyn) || !/^(num|bool)$/.test(v.t) || !name || !ts.isIdentifier(name) || !ts.isBlock(fn.node.body) || fn.node.body.statements.length < 2) return v;
      before.push(`let ${ident(name.text)} = ${v.code};`);
      return new Dyn(ident(name.text), v.t);
    });
    const inner = enter(fn, args);
    return [...before, ... actions(ts.isBlock(fn.node.body) ? fn.node.body.statements : [ts.factory.createReturnStatement(fn.node.body)], inner)];
  }
  return no("instruction", n);
}
/** `toast`, importe de sonner. */
const TOAST = { name: "toast" };
/** Instruction Rust d'un appel `toast(…)`, `toast.success(…)`, `toast.custom(…)` ou `toast.dismiss()`. */
function notification(how, n, s) {
  const given = n.arguments.map((x) => evaluate(x, s));
  if (how === "dismiss" && !given.length) return "toast::dismiss();";
  const start = how === "custom" ? `toast::custom(|_| view! {\n${child(apply(given[0], [], n), inUse, n)}\n})`
    : /^(|success|error|warning|info|loading)$/.test(how) ? `toast${how && `::${how}`}(${phrase(given[0], n)})` : no("notification", n);
  const button = (name, { label, onClick, ...rest }) => (Object.keys(rest).length ? no("notification", n) : `.${name}(${phrase(label, n)}, ${handler(onClick, undefined, n)})`);
  const options = Object.entries(given[1] ?? {}).map(([k, v]) => {
    if (k === "description") return `.description(${phrase(v, n)})`;
    if (k === "position") return `.position(ToastPosition::${variantName(v)})`;
    if (k === "duration") return v === Infinity ? ".persistent()" : `.duration(Duration::${v % 1000 ? `from_millis(${v})` : `from_secs(${v / 1000})`})`;
    if (k === "closeButton") return `.close_button(${v})`;
    if (k === "classNames") return `.classes(ToastClasses { ${Object.entries(v).map(([part, x]) => `${snake(part)}: ${str(x)}.into(), `).join("")}..ToastClasses::default() })`;
    if (k === "action" || k === "cancel") return button(k, v);
    if (k === "icon") return `.icon(|| view! {\n${child(v, inUse, n)}\n})`;
    return no("notification", n);
  });
  return `${start}${options.join("")}.show();`;
}
const phrase = (v, at) => (isDyn(v) ? dyn.string(v, true) : str(text(v, at)));
function assign(to, arg, s, at) {
  const before = to instanceof State ? to.read : Object.fromEntries(Object.entries(to).map(([k, f]) => [k, f.read]));
  let v = evaluate(arg, s);
  if (v instanceof Closure) v = apply(v, [before], at);
  const set = (f, v) => `${f.name}.set(${dyn.stored(v, f.t, () => no("valeur d'etat", at))});`;
  if (to instanceof State) return [set(to, v)];
  if (!v || isDyn(v)) no("valeur d'etat", at);
  return Object.entries(to).filter(([k]) => v[k] !== before[k]).map(([k, f]) => set(f, v[k] ?? no("valeur d'etat", at)));
}
/** Fermeture Rust d'un gestionnaire. `params` : valeurs recues, nommees comme l'argument Rust. */
function handler(fn, param, at) {
  if (fn instanceof Cases && fn.arms.length === 1) {
    const side = (x) => { if (x == null) return ["_", ""]; const [, name, code] = /^move \|(.+?)\| ([\s\S]*)$/.exec(handler(x, param, at)); return [name, code.replace(/^\{ ([\s\S]*) \}$/, "$1")]; };
    const yes = side(fn.arms[0].value), other = side(fn.other), name = yes[0] === "_" ? other[0] : yes[0];
    return `move |${name}| { if ${fn.arms[0].when.code.replaceAll(".get()", ".get_untracked()")} { ${yes[1]} }${other[1] ? ` else { ${other[1]} }` : ""} }`;
  }
  const lines = fn instanceof Setter ? (fn.state instanceof State ? [`${fn.state.name}.set(${dyn.stored(param, fn.state.t, () => no("gestionnaire", at))});`] : no("gestionnaire", at))
    : fn instanceof Closure ? actions(ts.isBlock(fn.node.body) ? fn.node.body.statements : [ts.factory.createExpressionStatement(fn.node.body)], enter(fn, [param]))
    : no("gestionnaire", at);
  const code = readFirst(lines).join("\n"), known = param && (param.name ?? param.code), name = known && new RegExp(`\\b${known}\\b`).test(code) ? known : "_";
  return lines.length === 1 && /^[^;]*;$/.test(code) && !code.endsWith(".show();") ? `move |${name}| ${code.slice(0, -1)}` : `move |${name}| {${lines.length > 1 ? `\n${code}\n` : ` ${code} `}}`;
}

/** Assemble des enfants. Deux textes voisins restent deux noeuds, comme chez React : le placement des glyphes en depend. */
function joinKids(parts) {
  const out = [];
  for (const part of parts.flatMap((p) => (Array.isArray(p) ? p : [p])).filter(Boolean)) {
    const isText = (s) => /^\{?r?#?"/.test(s) && !s.includes("\n<");
    // Entre accolades, sinon la macro de Leptos les reunit.
    out.push(out.length && isText(part) && isText(out.at(-1)) && !part.startsWith("{") ? `{${part}}` : part);
  }
  return out.join("\n");
}

/** Enfant JSX deja evalue -> code de vue. */
function child(v, used, at) {
  if (v === null || v === undefined || typeof v === "boolean" || v === "") return "";
  if (Array.isArray(v)) return joinKids(v.map((x) => child(x, used, at)));
  if (v instanceof View) return v.lets.length ? `{\n${v.lets.join("\n")}\nview! {\n${exampleJsx(v.node, used, v.scope)}\n}\n}` : exampleJsx(v.node, used, v.scope);
  if (v instanceof Dyn && v.still) return `{${v.code}}`;
  if (isDyn(v)) return dynamicChild(v, used, at);
  if (v instanceof Each) return eachValue(v.fn, used, at);
  return str(text(v, at));
}

/** Enfant qui change avec l'etat : un texte, ou une vue par branche. */
function dynamicChild(v, used, at) {
  const empty = (x) => x === null || x === undefined || typeof x === "boolean" || x === "";
  const all = dyn.leaves(v);
  if (all.some((x) => x instanceof Dyn && x.t === "bool")) no("texte", at);
  if (all.every((x) => empty(x) || typeof x !== "object" || x instanceof Dyn)) {
    const some = v instanceof Cases && v.arms.length === 1 && !(v.arms[0].value instanceof Cases) && !empty(v.arms[0].value) && empty(v.other);
    if (some) { const said = dyn.string(v.arms[0].value); return `{move || (${v.arms[0].when.code}).${/^"[^"]*"$/.test(said) ? `then_some(${said})` : `then(|| ${said})`}}`; }
    return `{move || ${dyn.string(v instanceof Cases ? dyn.map(v, (x) => (empty(x) ? null : x)) : v)}}`;
  }
  const view = (x) => `view! {\n${child(x, used, at)}\n}`;
  if (v.arms.length === 1 && !(v.arms[0].value instanceof Cases) && empty(v.other)) return `{move || (${v.arms[0].when.code}).then(|| ${view(v.arms[0].value)})}`;
  return `{move || ${dyn.chain(v, (x) => (empty(x) ? "().into_any()" : `${view(x)}.into_any()`))}}`;
}

/** Une etiquette par valeur choisie. */
function eachValue(fn, used, at) {
  used.add("ComboboxValue");
  const one = (v) => `view! {\n${child(apply(fn, [v], at), used, at)}\n}`;
  if (picker.items.every((x) => typeof x === "string")) {
    const value = new Dyn("value", "str");
    value.still = true;
    return `<ComboboxValue each=|value: String| ${one(value)} />`;
  }
  const arms = picker.items.map((x) => `${str(choiceKey(x, at))} => ${one(x)}.into_any(),`);
  return `<ComboboxValue each=|value: String| match value.as_str() {\n${arms.join("\n")}\n_ => ().into_any(),\n} />`;
}

/** Cle d'une valeur de liste : les exemples passent parfois l'objet entier. */
function choiceKey(v, at) {
  if (v === null || v === undefined) return "";
  if (picker?.key && typeof v === "object" && !isDyn(v)) return text(apply(picker.key, [v], at), at);
  if (typeof v === "object" && !Array.isArray(v) && !isDyn(v) && !(v instanceof View)) return choiceKey("value" in v ? v.value : v.name ?? v.id ?? no("valeur de liste", at), at);
  return text(v, at);
}
/** Couples valeur et libelle, a plat meme quand la source est groupee. */
function choicePairs(v, at) {
  if (!Array.isArray(v)) return v && typeof v === "object" && !isDyn(v) ? Object.entries(v).map(([value, label]) => ({ value, label })) : no("liste", at);
  return v.flatMap((x) => (x && typeof x === "object" && Array.isArray(x.items) ? choicePairs(x.items, at) : [x])).filter((x) => x.label != null);
}
/** Choix proposes par une recherche : le libelle est omis quand il repete la valeur. */
function searchables(v, at) {
  const pairs = v.flatMap((x) => (typeof x === "object" && Array.isArray(x.items) ? x.items : [x])).map((x) => [choiceKey(x, at), typeof x === "object" ? text(x.label ?? choiceKey(x, at), at) : x]);
  const same = pairs.every(([value, label]) => value === label);
  return `[${pairs.map(([value, label]) => (same ? str(value) : `(${str(value)}, ${str(label)})`)).join(", ")}]`;
}
/** Liste de choix en cours de traduction : valeurs rencontrees, et affichages qui en dependent. */
let picker = null;
function withPicker(multiple, render) {
  const outer = picker;
  picker = { multiple, values: new Map(), views: [], items: [], key: null };
  try {
    let code = render();
    for (const { mark, make } of picker.views) code = code.replace(mark, () => make(picker));
    return code;
  } finally { picker = outer; }
}
/** `{(valeur) => …}` : une branche par valeur possible. */
function valueView(fn, used, at) {
  const mark = `@@vue${picker.views.length}@@`;
  const shape = (v) => (v === null || v === undefined || typeof v === "boolean" ? '""' : typeof v === "object" && !isDyn(v) ? `view! {\n${child(v, used, at)}\n}` : null);
  const make = ({ multiple, values, chosen }) => {
    if (multiple) {
      const v = apply(fn, [new Dyn("chosen", "values")], at);
      return dyn.leaves(v).every((x) => typeof x !== "object" || x instanceof Dyn) ? dyn.string(v, true) : dyn.chain(v, (x) => `${shape(x) ?? str(text(x, at))}.into_any()`);
    }
    // Une vue qui lit la valeur sans la tester ne prevoit pas l'absence de choix.
    const none = () => { if (chosen) return undefined; try { const v = apply(fn, [null], at); shape(v); return v; } catch (e) { if (e instanceof Unsupported) return undefined; throw e; } };
    const arms = [...values].filter(([key]) => key !== "").map(([key, v]) => [str(key), apply(fn, [v], at)]);
    const other = values.has("") ? apply(fn, [values.get("")], at) : none();
    // Sans element vide, une liste qui a un choix au depart en a toujours un.
    const all = [...arms.map((a) => a[1]), other];
    const plain = all.every((x) => x === undefined || typeof x === "string");
    const arm = (x) => (plain ? str(x ?? "") : `${shape(x) ?? str(text(x, at))}.into_any()`);
    return `match chosen.first() {\n${arms.map(([key, x]) => `${key} => ${arm(x)},`).join("\n")}\n_ => ${arm(other)},\n}`;
  };
  picker.views.push({ mark, make });
  return `view=|chosen: Values| ${mark}`;
}

/** Noms a remplacer dans l'exemple en cours (composants shadcn homonymes de ceux de ReUI). */
let alias = {};
const PICKERS = new Set(["Select", "Combobox"]);
function exampleJsx(n, used, s) {
  n = strip(n);
  if (ts.isJsxElement(n) && PICKERS.has(n.openingElement.tagName.getText())) {
    const multiple = n.openingElement.attributes.properties.some((a) => ts.isJsxAttribute(a) && a.name.getText() === "multiple");
    return withPicker(multiple, () => element(n, used, s));
  }
  return element(n, used, s);
}
function element(n, used, s) {
  if (ts.isJsxText(n)) { const t = jsxText(n.text); return t ? str(t) : ""; }
  if (ts.isJsxExpression(n)) return n.expression ? child(evaluate(n.expression, s), used, n) : "";
  if (ts.isJsxFragment(n)) return joinKids(n.children.map((c) => exampleJsx(c, used, s)));
  if (!ts.isJsxElement(n) && !ts.isJsxSelfClosingElement(n)) return child(evaluate(n, s), used, n);
  const open = ts.isJsxElement(n) ? n.openingElement : n;
  const tag = alias[open.tagName.getText()] ?? open.tagName.getText();
  if (/^(React\.)?Fragment$/.test(tag) && ts.isJsxElement(n)) return joinKids(n.children.map((c) => exampleJsx(c, used, s)));
  if (tag === "ComboboxPrimitive.Trigger") {
    used.add("ComboboxTrigger");
    return `<ComboboxTrigger icon=|| view! {\n${joinKids(n.children.map((c) => exampleJsx(c, used, s)))}\n} />`;
  }
  const spreads = new Map();
  const value = (a) => (spreads.has(a) ? spreads.get(a) : !a.initializer ? undefined : evaluate(ts.isJsxExpression(a.initializer) ? a.initializer.expression : a.initializer, s));
  const isComp = /^[A-Z]/.test(tag);
  const cls = (v, a) => {
    const owned = isComp, live = (code) => (owned ? `Signal::derive(move || ${code})` : `move || ${code}`);
    if (v instanceof StyleOf) { used.add(v.name); return `${v.name}()`; }
    if (v instanceof Classes) {
      used.add("cn");
      const code = `cn!(${v.parts.map((p) => (isDyn(p) ? dyn.string(dyn.map(p, (x) => (x instanceof Dyn ? x : x || ""))) : str(p))).join(", ")})`;
      return v.parts.some(isDyn) ? live(code) : code;
    }
    if (isDyn(v)) return live(dyn.string(dyn.map(v, (x) => (x instanceof Classes ? x.parts.join(" ") : x instanceof Dyn ? x : x || "")), owned));
    return typeof v === "string" ? str(v) : no("classe", a);
  };
  if (tag === "IconPlaceholder") return iconFrom(open, value, cls);
  if (isComp && !API[tag] && s.get(tag) instanceof Closure) return child(instance(n, open, s.get(tag), value, s), used, open);
  const api = isComp ? API[tag] ?? no(`composant ${tag}`) : null;
  if (isComp) used.add(tag);
  const attrs = [];
  let body = null, renderKids = "", refer = "";
  const given = new Map();
  for (const a of open.attributes.properties) {
    if (!ts.isJsxSpreadAttribute(a)) { given.delete(a.name.getText()); given.set(a.name.getText(), a); continue; }
    const all = evaluate(a.expression, s);
    if (!all || isDyn(all) || "children" in all) no("spread", a);
    for (const [k, v] of Object.entries(all)) { const each = { name: a.expression, initializer: a.expression, getText: () => a.getText() }; spreads.set(each, v); given.delete(k); given.set(k, each); }
  }
  const prop = (name) => { const a = given.get(name); return a ? value(a) : null; };
  // Enfant ecrit comme une fonction : rendu de chaque element, ou de la valeur choisie.
  const called = ts.isJsxElement(n) ? n.children.filter((c) => ts.isJsxExpression(c) && c.expression && isFn(strip(c.expression))) : [];
  const fnChild = called.length === 1 ? evaluate(called[0].expression, s) : null;
  if (tag === "Combobox") {
    const items = prop("items");
    picker.key = prop("itemToStringValue");
    picker.items = items.flatMap((x) => (typeof x === "object" && Array.isArray(x.items) ? x.items : [x]));
    picker.source = items;
  }
  if (tag === "ComboboxList" || tag === "ComboboxCollection") {
    const source = tag === "ComboboxList" ? picker.source : picker.group;
    if (fnChild) body = joinKids(source.map((x, i) => child(apply(fnChild, [x, i], n), used, n)));
    else if (tag === "ComboboxList") attrs.push("filter=false");
  }
  const group = picker?.group;
  if (tag === "ComboboxGroup") picker.group = prop("items");
  if (tag === "ComboboxValue" && fnChild && picker.multiple) return child(apply(fnChild, [new Dyn("chosen", "values")], n), used, n);
  if (tag === "SelectItem" || tag === "ComboboxItem") {
    const v = prop("value");
    const key = choiceKey(v, n);
    if (picker && !picker.values.has(key)) picker.values.set(key, v);
  }
  const shown = /^(Select|Combobox)Value$/.test(tag) && ts.isJsxElement(n) ? n.children.filter((c) => ts.isJsxExpression(c) && c.expression) : [];
  if (shown.length === 1) {
    const fn = evaluate(shown[0].expression, s);
    if (fn instanceof Closure) { used.add("Values"); attrs.push(valueView(fn, used, n)); body = " "; }
  }
  for (const [k, a] of given) {
    if (k === "key") continue;
    if (k === "ref" && value(a) instanceof Dyn && value(a).t === "anchor") { attrs.push(`anchor=${value(a).code}`); continue; }
    if (k === "ref" && value(a) instanceof Dyn && value(a).t === "ref") { refer = ` ${isComp ? "{..} " : ""}node_ref=${value(a).code}`; continue; }
    if (PICKERS.has(tag) && k === "defaultValue" && value(a) != null && !picker.multiple) {
      picker.chosen = true;
      if (choiceKey(value(a), a) === "") picker.values.set("", value(a));
    }
    if (PICKERS.has(tag) && picker.multiple && /^(value|defaultValue|onValueChange)$/.test(k)) {
      const v = value(a);
      if (k !== "defaultValue") no("choix multiple controle", a);
      attrs.push(`default_values=${propFrom({ kind: "list" }, v.map((x) => choiceKey(x, a)), a)}`);
      continue;
    }
    if (api?.props[k]?.kind === "ignore") continue;
    if (/^on[A-Z]/.test(k) && !api?.props[k]) { attrs.push(listener(tag, k, value(a), a)); continue; }
    if (/^on[A-Z]/.test(k)) { attrs.push(`${api.props[k].rust}=${callback(api.props[k], value(a), a)}`); continue; }
    if (api && k === "render") { if (!api.render) no("render", a); const [as, inner] = asRender(strip(a.initializer.expression), used, s, cls); attrs.push(`render=${as}`);
      // Sans `nativeButton={false}`, Base UI laisse a l'element son propre role.
      if (tag === "Button" && !/^As::button|button_as/.test(as) && !open.attributes.properties.some((x) => x.name?.getText() === "nativeButton")) attrs.push("native_button=true");
      renderKids = inner; continue; }
    const bareAttr = !a.initializer, v = value(a);
    if (!bareAttr && (v === undefined || v === null)) continue;
    if (k === "className") { if (!(v instanceof Classes && !v.parts.length)) attrs.push(`class=${cls(v, a)}`); else if (!isComp) attrs.push('class=""'); continue; }
    if (k === "style") { attrs.push(`${isComp ? "attr:" : ""}style=${str(cssFrom(v, a))}`); continue; }
    const read = a.initializer && ts.isJsxExpression(a.initializer) ? strip(a.initializer.expression) : null;
    if (tag === "FileType" && k === "type" && typeof v === "string" && read && ts.isCallExpression(read)) { used.add("get_file_type"); attrs.push(`r#type=get_file_type(${str(evaluate(read.arguments[0], s))})`); continue; }
    if (api?.props[k]) { attrs.push(`${api.props[k].rust}=${propFrom(api.props[k], bareAttr ? true : v, a, used)}`); continue; }
    if (isComp && k === "data-slot") { attrs.push(`data_slot=${str(v)}`); continue; }
    if (/^(Textarea|InputGroupTextarea|textarea)$/.test(tag) && k === "value" && isDyn(v)) { attrs.push(`prop:value=move || ${dyn.string(v)}`); body = `{move || ${dyn.string(v)}}`; continue; }
    if (tag === "Textarea" && k === "defaultValue") { body = str(text(v, a)); continue; }
    if (k === "defaultValue" && !["Input", "InputGroupInput", "input"].includes(tag)) no("defaultValue", a);
    if (k === "defaultChecked" && isComp) continue; // React ne l'ecrit pas sur un conteneur.
    const html = k === "defaultValue" ? "value" : HTML_ATTR[k] ?? k;
    if (isComp && /[A-Z]/.test(html)) no(`prop inconnue ${k}`, a);
    let out;
    if (isDyn(v)) {
      out = BOOL_ATTR.has(html) ? `move || ${dyn.boolean(v)}` : `move || ${dyn.string(v)}`;
      // Un champ pilote par l'etat : React tient a jour la propriete et l'attribut.
      if (k === "value") attrs.push(`prop:value=${out}`);
    } else if (BOOL_ATTR.has(html)) { if (v === false) continue; out = '""'; }
    else if (bareAttr) out = bare(k);
    else out = str(text(v, a));
    attrs.push(`${isComp ? "attr:" : ""}${html}=${out}`);
  }
  const kids = body === " " ? "" : renderKids || body || (ts.isJsxElement(n) ? joinKids(n.children.map((c) => exampleJsx(c, used, s))) : "");
  if (tag === "ComboboxGroup") picker.group = group;
  if (tag === "AvatarImage" && !attrs.some((a) => a.startsWith("src="))) no("image sans adresse", n);
  if (kids && api && !api.children) no(`enfants de ${tag}`);
  // Leptos enveloppe d'un <g> les traces fixes d'un <svg> monte apres coup : on les pose d'un bloc.
  const fixed = tag === "svg" && /^(\s*<\/?[a-zA-Z]+(\s+[\w:-]+="[^"]*")*\s*\/?>)+\s*$/.test(kids);
  if (fixed) attrs.push(`inner_html={r##"${kids.replace(/>\s+</g, "><").trim()}"##}`);
  const at = (attrs.length ? " " + attrs.join(" ") : "") + refer;
  if (fixed) return `<${tag}${at} />`;
  return kids ? `<${tag}${at}>\n${kids}\n</${tag}>` : `<${tag}${at} />`;
}
/** Composant ecrit dans l'exemple : son rendu remplace l'appel. */
function instance(n, open, fn, value, s) {
  const props = {};
  for (const a of open.attributes.properties) {
    if (ts.isJsxSpreadAttribute(a)) Object.assign(props, evaluate(a.expression, s));
    else if (a.name.getText() !== "key") props[a.name.getText()] = a.initializer ? value(a) : true;
  }
  if (ts.isJsxElement(n) && n.children.length) props.children = n.children.map((c) => (ts.isJsxExpression(c) ? (c.expression ? evaluate(c.expression, s) : null) : new View(c, s)));
  const outer = lets;
  lets = [];
  try {
    const view = apply(fn, [props], open);
    return lets.length ? (view instanceof View ? new View(view.node, view.scope, lets) : no("composant local", open)) : view;
  } finally { lets = outer; }
}
const EVENTS = { onClick: "click", onSubmit: "submit", onFocus: "focus", onBlur: "blur", onSelect: "select", onKeyDown: "keydown", onKeyUp: "keyup", onMouseEnter: "mouseenter", onMouseLeave: "mouseleave" };
function listener(tag, k, fn, at) {
  const name = k === "onChange" && /input|textarea/i.test(tag) ? "input" : EVENTS[k] ?? no("evenement", at);
  return `on:${name}=${handler(fn, new Dyn("ev", "event"), at)}`;
}
function callback(p, fn, at) {
  if (p.arg === "choice") {
    const some = new Dyn("Some(next).filter(|v| !v.is_empty())", "ostr");
    some.name = "next";
    try { return handler(fn, some, at).replace("move |next|", "move |next: String|"); } catch (e) { if (!(e instanceof Unsupported)) throw e; }
    return handler(fn, new Dyn("next", "str"), at);
  }
  return handler(fn, p.arg === "none" ? undefined : new Dyn("next", p.arg ?? no("evenement", at)), at);
}
function propFrom(p, v, at, used) {
  if (p.kind === "anchor") return v.code;
  if (p.kind === "view") return `|| view! {\n${child(v, used, at)}\n}`;
  if (p.kind === "indicators") return `StepIndicators::default()${Object.entries(v).map(([state, x]) => `.${state}(|| view! {\n${child(x, used, at)}\n})`).join("")}`;
  if (isDyn(v)) {
    const live = (code) => /^(\w+)\.get\(\)$/.exec(code)?.[1] ?? `Signal::derive(move || ${code})`;
    if (p.kind === "enum") return live(dyn.chain(v, (x) => (typeof x === "string" ? `${p.enum}::${variantName(x)}` : no("enum", at))));
    if (p.kind === "bool") return live(dyn.boolean(v));
    if (p.kind === "string") return live(dyn.string(v, true));
    if (p.kind === "choice") return v instanceof Dyn && v.t === "ostr" ? `Signal::derive(move || ${v.code}.unwrap_or_default())` : live(dyn.string(v, true));
    if (p.kind === "int") return live(dyn.leaves(v).some((x) => x == null) ? dyn.chain(v, (x) => (x == null ? "None" : `Some(${x instanceof Dyn ? x.code : x})`)) : dyn.number(v));
    if (p.kind === "number") return live(dyn.chain(v, (x) => (x instanceof Dyn ? `f64::from(${x.code})` : propFrom(p, x, at))));
    no("prop", at);
  }
  if (p.kind === "enum") return typeof v === "string" ? `${p.enum}::${variantName(v)}` : no("enum", at);
  if (p.kind === "string") return str(text(v, at));
  if (p.kind === "choice") return str(choiceKey(v, at));
  if (p.kind === "choices") return `[${choicePairs(v, at).map((x) => `(${str(choiceKey(x.value, at))}, ${str(text(x.label, at))})`).join(", ")}]`;
  if (p.kind === "searchables") return searchables(v, at);
  if (p.kind === "keys") return `[${v.map((x) => str(choiceKey(x, at))).join(", ")}]`;
  if (p.kind === "errors") return `vec![${v.filter((x) => x?.message).map((x) => `${str(text(x.message, at))}.to_string()`).join(", ")}]`;
  if (p.kind === "size") return typeof v === "string" ? str(v) : propFrom({ kind: "number" }, v, at);
  if (p.kind === "regexp") return Object.keys(REGEXPS).find((name) => REGEXPS[name] === v) ?? str(text(v, at));
  if (p.kind === "numbers") {
    const one = (x) => propFrom({ kind: "number" }, x, at);
    return Array.isArray(v) ? `[${v.map(one).join(", ")}]` : one(v);
  }
  if (p.kind === "list") return Array.isArray(v) ? (v.length ? `[${v.map((x) => str(text(x, at))).join(", ")}]` : "Values::default()") : no("liste", at);
  if (p.kind === "bool") return typeof v === "boolean" ? String(v) : no("booleen", at);
  if (p.kind === "int") return Number.isInteger(v) ? String(v) : no("nombre", at);
  if (p.kind === "number") return typeof v === "number" ? (Number.isInteger(v) ? v.toFixed(1) : String(v)) : no("nombre", at);
  return no("prop", at);
}
function cssFrom(v, at) {
  if (typeof v !== "object") no("style", at);
  return Object.entries(v).filter(([, x]) => x != null).map(([k, x]) => `${k.startsWith("--") ? k : k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase())}:${typeof x === "number" && x !== 0 && !k.startsWith("--") && !/^(opacity|zIndex|flex|flexGrow|flexShrink|lineHeight|fontWeight|order)$/.test(k) ? x + "px" : text(x, at)}`).join(";");
}
function iconFrom(open, value, cls) {
  let name = null; const rest = [];
  for (const a of open.attributes.properties) {
    if (ts.isJsxSpreadAttribute(a)) no("spread icone", a);
    const k = a.name.getText();
    if (["tabler", "hugeicons", "phosphor", "remixicon", "key"].includes(k)) continue;
    const v = value(a);
    if (a.initializer && v == null) continue;
    if (k === "lucide") name = v;
    else if (k === "className") rest.push(`class=${cls(v, a)}`);
    else if (isDyn(v)) no("attribut icone", a);
    else if (k === "strokeWidth") rest.push(`stroke_width=${str(text(v, a))}`);
    else if (k === "style") rest.push(`attr:style=${str(cssFrom(v, a))}`);
    else if (/^(size|width|height|color)$/.test(k)) no("attribut icone", a);
    else rest.push(`attr:${HTML_ATTR[k] ?? k}=${a.initializer ? str(text(v, a)) : bare(k)}`);
  }
  if (typeof name !== "string") no("icone dynamique", open);
  if (rest.some((r) => /^attr:(aria-|role=|title=)/.test(r))) rest.unshift("decorative=false");
  if (!LUCIDE.has(snake(name).toUpperCase())) return "";
  return `<Icon icon=lucide::${snake(name).toUpperCase()}${rest.length ? " " + rest.join(" ") : ""} />`;
}
/** Composants utilisables dans `render` : fonction Rust qui donne leur apparence, et ses arguments par defaut. */
const LOOKS = {
  Button: ["button_as", { variant: "ButtonVariant::Default", size: "ButtonSize::Default" }],
  InputGroupButton: ["input_group_button_as", { variant: "ButtonVariant::Ghost", size: "InputGroupButtonSize::Xs" }],
  InputGroupAddon: ["input_group_addon_as", { align: "InputGroupAddonAlign::InlineStart" }],
  Toggle: ["toggle_as", { variant: "ToggleVariant::Default", size: "ToggleSize::Default" }],
  Avatar: ["avatar_as", { size: "AvatarSize::Default" }],
  FramePanel: ["frame_panel_as", {}],
};

/** `render={<Button …>}` : renvoie l'element imite et ses eventuels enfants. */
function asRender(v, used, s, cls) {
  const open = ts.isJsxElement(v) ? v.openingElement : v;
  const tag = open.tagName?.getText() ?? no("render", v);
  const look = LOOKS[tag];
  if (!look && /^[A-Z]/.test(tag)) no("render composant", open);
  const args = { ...look?.[1] };
  let rest = "";
  for (const a of open.attributes.properties) {
    if (ts.isJsxSpreadAttribute(a)) no("spread", a);
    const k = a.name.getText();
    const val = !a.initializer ? true : evaluate(ts.isJsxExpression(a.initializer) ? a.initializer.expression : a.initializer, s);
    if (args[k]) args[k] = propFrom(API[tag].props[k], val, a);
    else if (k === "className") rest += `.with_class(${cls(val, a)})`;
    // Les boutons portent deja ce type.
    else if (look && k === "type" && val === "button") continue;
    else if (k === "onClick") rest += `.on_click(${handler(val, undefined, a).replace("move |_|", "move ||")})`;
    else if (k === "style") rest += `.attr("style", ${str(cssFrom(val, a))})`;
    else if (!look || /^(aria-|data-)|^(id|title)$/.test(k)) rest += `.attr(${str(HTML_ATTR[k] ?? k)}, ${isDyn(val) ? `Signal::derive(move || ${dyn.string(val, true)})` : str(text(val, a))})`;
    else no("render composant", open);
  }
  const kids = ts.isJsxElement(v) ? joinKids(v.children.map((c) => exampleJsx(c, used, s))) : "";
  return [`${look ? look[0] : `As::${tag}`}(${Object.values(args).join(", ")})${rest}`, kids];
}

const REGEXPS = { REGEXP_ONLY_DIGITS: "^\\d+$", REGEXP_ONLY_CHARS: "^[a-zA-Z]+$", REGEXP_ONLY_DIGITS_AND_CHARS: "^[a-zA-Z0-9]+$" };
const exported = (s) => !!s.modifiers?.some((m) => m.kind === K.ExportKeyword);
function examples() {
  Object.assign(API, JSON.parse(readFileSync(join(import.meta.dirname, "api.json"), "utf8")));
  const dir = join(ROOT, "crates/rustui-examples/src/generated");
  rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const ok = [], missing = [], reasons = {}, cats = [];
  for (const cat of readdirSync(EXAMPLES).filter((d) => statSync(join(EXAMPLES, d)).isDirectory())) {
    const metaPath = join(EXAMPLES, cat, "meta.json");
    const meta = Object.fromEntries((existsSync(metaPath) ? JSON.parse(readFileSync(metaPath, "utf8")) : []).map((m) => [m.name, m]));
    const info = (id) => ({ id, category: cat, title: meta[id]?.title ?? id, description: meta[id]?.description ?? "", best_for: meta[id]?.guidance?.bestFor ?? "", wide: (meta[id]?.meta?.gridSize ?? meta[id]?.gridSize) === 1 });
    const fns = []; const used = new Set();
    const files = readdirSync(join(EXAMPLES, cat)).filter((f) => /^c-.*\.tsx$/.test(f)).sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
    for (const f of files) {
      const id = f.slice(0, -4);
      const manual = join(ROOT, "crates/rustui-examples/src/manual", `${snake(id)}.rs`);
      try {
        if (existsSync(manual)) no("ecrit a la main");
        const sf = parseFile(join(EXAMPLES, cat, f));
        const scope = new Scope();
        alias = {};
        for (const s of sf.statements) if (ts.isImportDeclaration(s) && /\/ui\/(alert|badge)$/.test(s.moduleSpecifier.text))
          for (const e of s.importClause.namedBindings.elements) alias[e.name.text] = `Shadcn${e.name.text}`;
        for (const s of sf.statements) if (ts.isImportDeclaration(s) && /\/reui\/file-type$/.test(s.moduleSpecifier.text))
          for (const e of s.importClause.namedBindings.elements) if (/^[A-Z_]+$/.test(e.name.text)) scope.vars.set(e.name.text, FILES[e.name.text]);
        for (const s of sf.statements) if (ts.isImportDeclaration(s) && s.moduleSpecifier.text === "sonner") scope.vars.set("toast", TOAST);
        for (const s of sf.statements) if (ts.isImportDeclaration(s) && s.moduleSpecifier.text === "input-otp")
          for (const e of s.importClause.namedBindings.elements) if (REGEXPS[e.name.text]) scope.vars.set(e.name.text, REGEXPS[e.name.text]);
        for (const s of sf.statements) if (!ts.isImportDeclaration(s) && !(ts.isFunctionDeclaration(s) && exported(s)) && !(ts.isExpressionStatement(s) && ts.isStringLiteral(s.expression))) declare(s, scope);
        const fn = sf.statements.filter((s) => ts.isFunctionDeclaration(s) && exported(s));
        if (fn.length !== 1) no("fonctions multiples");
        current = id; lets = [];
        const u = (inUse = new Set());
        const view = body(fn[0].body.statements, scope);
        if (!(view instanceof View)) no("corps non trivial");
        const code = exampleJsx(view.node, u, view.scope).replace(/(\w+)\.len\(\) == 0/g, "$1.is_empty()");
        // Un champ d'etat que l'exemple n'affiche nulle part ne sert a rien dans le code Rust.
        const states = lets.filter((l, i) => {
          const name = l.match(/^let (\w+) = RwSignal/)?.[1];
          return !name || [code, ...lets.slice(i + 1)].some((other) => new RegExp(`\\b${name}\\b`).test(other));
        });
        u.forEach((x) => used.add(x));
        fns.push(`#[component]\npub fn ${pascal(id)}() -> impl IntoView {\n${states.map((l) => `    ${l}\n`).join("")}    view! {\n${pretty(code)}\n    }\n}\n`);
        ok.push({ ...info(id), component: pascal(id), uses: [...u].filter((x) => API[x]).sort(), interactive: states.length > 0 || /\btoast\b/.test(code) || [...u].some((x) => LIVE.has(x)) });
      } catch (e) {
        if (!(e instanceof Unsupported)) throw e;
        // Un exemple ecrit a la main, dans son propre fichier, passe avant la traduction.
        if (existsSync(manual)) {
          const uses = [...new Set([...readFileSync(manual, "utf8").matchAll(/<([A-Z]\w+)/g)].map((m) => m[1]))].filter((x) => API[x]).sort();
          ok.push({ ...info(id), component: pascal(id), manual: true, uses, interactive: true });
          continue;
        }
        const r = e.message.split(":")[0]; (reasons[r] ??= []).push(id);
        missing.push({ ...info(id), reason: e.message.slice(0, 120).replace(/^composant /, "it uses a component without a Rust version, ") });
      }
    }
    if (!fns.length) continue;
    const text = fns.join("\n");
    writeFileSync(join(dir, `${snake(cat)}.rs`), `// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/${cat} (MIT, Keenthemes Inc). Ne pas modifier.\nuse leptos::prelude::*;\nuse rustui::*;\n${text.includes("lucide::") ? "use rustui::icons::lucide;\n" : ""}${text.includes("Duration::") ? "use std::time::Duration;\n" : ""}\n${text}`);
    cats.push(snake(cat));
  }
  writeFileSync(join(dir, "mod.rs"), `// @generated par tools/codegen/port.mjs. Ne pas modifier.\n// Les tableaux de l'original donnent parfois la même valeur à deux étapes.\n#![allow(clippy::if_same_then_else)]\n\nuse leptos::prelude::*;\n\n${cats.map((c) => `pub mod ${c};`).join("\n")}\n\n/// Construit la vue d'un exemple.\npub type Render = fn() -> AnyView;\n\n/// Exemples portés : identifiant ReUI, catégorie et fonction de rendu.\npub static EXAMPLES: &[(&str, &str, Render)] = &[\n${ok.map((e) => `    (${str(e.id)}, ${str(e.category)}, || ${e.manual ? `crate::manual::${snake(e.id)}` : snake(e.category)}::${e.component}().into_any()),`).join("\n")}\n];\n\n/// Sous-ensemble qui a un comportement dans le navigateur ; les autres n'ont pas besoin de JavaScript.\npub static INTERACTIVE: &[(&str, Render)] = &[\n${ok.filter((e) => e.interactive).map((e) => `    (${str(e.id)}, || ${e.manual ? `crate::manual::${snake(e.id)}` : snake(e.category)}::${e.component}().into_any()),`).join("\n")}\n];\n`);
  writeFileSync(join(ROOT, "crates/rustui-examples/manifest.json"), JSON.stringify({ ported: ok, missing }, null, 1));
  console.log(`${ok.length} exemples traduits`);
  for (const [r, l] of Object.entries(reasons).sort((a, b) => b[1].length - a[1].length).slice(0, 45)) console.log(`  ${l.length}\t${r}\t(${l.slice(0, 3).join(" ")})`);
}

Object.assign(API, MANUAL);
({ components, examples })[process.argv[2]]?.() ?? null;
