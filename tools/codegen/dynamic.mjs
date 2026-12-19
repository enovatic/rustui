// Valeurs qui dependent d'un etat React : elles deviennent des expressions Rust lues dans une fermeture reactive.

/** Expression Rust. `t` : bool, num (i32), str (String), ostr / onum (Option). `p` : priorite de l'operateur principal. */
export class Dyn {
  constructor(code, t, p = 9) { this.code = code; this.t = t; this.p = p; }
}
/** Valeur choisie selon des conditions : chaque operation s'applique a chacune des branches. */
export class Cases {
  constructor(arms, other) { this.arms = arms; this.other = other; }
}
/** Etat local : le signal, son type et sa lecture. */
export class State {
  constructor(name, t) { this.name = name; this.t = t; this.read = new Dyn(`${name}.get()`, t); }
}
export class Setter { constructor(state) { this.state = state; } }

export const isDyn = (v) => v instanceof Dyn || v instanceof Cases;
const wrap = (d, min) => (d.p < min ? `(${d.code})` : d.code);
export const bool = (code, p = 9) => new Dyn(code, "bool", p);

export function map(v, f) {
  return v instanceof Cases ? tidy(v.arms.map((a) => ({ when: a.when, value: map(a.value, f) })), map(v.other, f)) : f(v);
}
const same = (a, b) => a === b || (a instanceof Dyn && b instanceof Dyn && a.code === b.code);
function tidy(arms, other) {
  while (arms.length && same(arms.at(-1).value, other)) arms = arms.slice(0, -1);
  return arms.length ? new Cases(arms, other) : other;
}

export function not(v) {
  v = truth(v);
  if (typeof v === "boolean") return !v;
  const eq = / (==|!=) /.exec(v.code);
  if (eq && v.p === 2) return bool(v.code.replace(eq[0], eq[1] === "==" ? " != " : " == "), 2);
  return /^![\w.(!]/.test(v.code) && v.p === 8 ? bool(v.code.slice(1)) : bool(`!${wrap(v, 8)}`, 8);
}

/** Vrai ou faux au sens de JavaScript. */
export function truth(v) {
  if (v instanceof Dyn) {
    if (v.t === "bool") return v;
    if (v.t === "str") return bool(`!${wrap(v, 9)}.is_empty()`, 8);
    if (v.t === "num") return bool(`${wrap(v, 3)} != 0`, 2);
    return bool(`${wrap(v, 9)}.is_some()`);
  }
  if (v instanceof Cases) {
    const other = truth(v.other);
    return v.arms.reduceRight((rest, a) => either(a.when, truth(a.value), rest), other);
  }
  return !!v;
}
function either(when, yes, no) {
  if (yes === true && no === false) return when;
  if (yes === false && no === true) return not(when);
  if (yes === true) return or(when, no);
  if (no === false) return and(when, yes);
  if (yes === no) return yes;
  return bool(`if ${when.code} { ${code(yes)} } else { ${code(no)} }`, 0);
}
const code = (v) => (v instanceof Dyn ? v.code : String(v));
const or = (a, b) => bool(`${wrap(a, 1)} || ${wrap(b, 1)}`, 0.5);
const and = (a, b) => bool(`${wrap(a, 2)} && ${wrap(b, 2)}`, 1);

/** `cond ? yes() : no()` */
export function pick(cond, yes, no) {
  const c = truth(cond);
  if (typeof c === "boolean") return c ? yes() : no();
  const a = yes(), b = no();
  // Un choix imbrique dans la branche negative prolonge la chaine.
  return b instanceof Cases && b.arms.length < 40 ? tidy([{ when: c, value: a }, ...b.arms], b.other) : tidy([{ when: c, value: a }], b);
}

const CMP = { "===": "==", "!==": "!=", "<": "<", ">": ">", "<=": "<=", ">=": ">=" };
export function binary(op, l, r, no) {
  if (!isDyn(l) && !isDyn(r)) {
    if ([l, r].some((x) => x !== null && typeof x === "object")) return no();
    const f = { "===": () => l === r, "!==": () => l !== r, "<": () => l < r, ">": () => l > r, "<=": () => l <= r, ">=": () => l >= r, "+": () => l + r, "-": () => l - r, "*": () => l * r, "%": () => l % r }[op];
    return f ? f() : no();
  }
  if (l instanceof Cases) return map(l, (x) => binary(op, x, r, no));
  if (r instanceof Cases) return map(r, (x) => binary(op, l, x, no));
  if (CMP[op]) {
    const [d, other, flip] = l instanceof Dyn ? [l, r, false] : [r, l, true];
    const eq = op === "===" || op === "!==", sign = CMP[op];
    if (d.t[0] === "o") {
      if (!eq) no();
      if (other === null || other === undefined) return bool(`${wrap(d, 9)}.is_${op === "===" ? "none" : "some"}()`);
      if (other instanceof Dyn) return bool(`${d.code} == ${other.t[0] === "o" ? other.code : `Some(${other.code})`}`, 2);
      return d.t === "ostr" ? bool(`${wrap(d, 9)}.as_deref() ${sign} Some(${text(other)})`, 2) : bool(`${wrap(d, 9)} ${sign} Some(${other})`, 2);
    }
    if (other === null || other === undefined) return op === "!==";
    const side = (v) => (v instanceof Dyn ? wrap(v, 3) : typeof v === "string" ? text(v) : String(v));
    return flip && !(other instanceof Dyn) && eq ? bool(`${side(d)} ${sign} ${side(other)}`, 2) : bool(`${side(l)} ${sign} ${side(r)}`, 2);
  }
  const num = (v) => typeof v === "number" ? Number.isInteger(v) : v instanceof Dyn && v.t === "num";
  if (num(l) && num(r) && ["+", "-", "*", "%"].includes(op)) {
    const p = op === "+" || op === "-" ? 3 : 4;
    const side = (v, min) => (v instanceof Dyn ? wrap(v, min) : String(v));
    return new Dyn(`${side(l, p)} ${op} ${side(r, p + 1)}`, "num", p);
  }
  if (op === "+") return template([l, r], no);
  return no();
}

const text = (s) => (/["\\]/.test(s) && !/"#|[\n\t\r]/.test(s) ? `r#"${s}"#` : JSON.stringify(s).replace(/\\u([\da-f]{4})/gi, "\\u{$1}"));

/** Texte compose de morceaux, constants ou non. */
export function template(parts, no) {
  const at = parts.findIndex((p) => p instanceof Cases && leaves(p).every((x) => !(x instanceof Dyn)));
  if (at >= 0) return map(parts[at], (x) => template(parts.map((p, i) => (i === at ? js(x) : p)), no));
  if (parts.every((p) => !isDyn(p))) return parts.map(js).join("");
  const args = [];
  const format = parts.map((p) => {
    if (!isDyn(p)) return js(p).replace(/[{}]/g, "$&$&");
    if (p instanceof Dyn && (p.t === "ostr" || p.t === "onum")) no();
    args.push(p instanceof Cases ? string(p, true) : p.code);
    return "{}";
  }).join("");
  return new Dyn(`format!(${[text(format), ...args].join(", ")})`, "str");
}
const js = (v) => (v === undefined ? "undefined" : String(v));

export const leaves = (v) => (v instanceof Cases ? [...v.arms.flatMap((a) => leaves(a.value)), ...leaves(v.other)] : [v]);
export function chain(v, leaf) {
  if (!(v instanceof Cases)) return leaf(v);
  return `if ${v.arms.map((a) => `${a.when.code} { ${chain(a.value, leaf)} }`).join(" else if ")} else { ${chain(v.other, leaf)} }`;
}

/** Expression Rust de type texte. `owned` impose String ; une branche vide donne Option. */
export function string(v, owned = false, optional = false) {
  const all = leaves(v);
  const opt = optional || all.some((x) => x === null || x === undefined || (x instanceof Dyn && x.t[0] === "o"));
  const own = owned || all.some((x) => x instanceof Dyn);
  return chain(v, (x) => {
    if (x === null || x === undefined) return "None";
    let c;
    if (x instanceof Dyn) {
      if (x.t === "ostr") return x.code;
      if (x.t === "onum") return `${x.code}.map(|v| v.to_string())`;
      c = x.t === "str" ? x.code : `${wrap(x, 9)}.to_string()`;
    } else c = text(String(x)) + (own ? ".to_string()" : "");
    return opt ? `Some(${c})` : c;
  });
}
export const boolean = (v) => code(truth(v));
export const number = (v) => chain(v, (x) => (x instanceof Dyn ? x.code : String(x)));

/** Valeur a ranger dans un etat de type `t`. */
export function stored(v, t, no) {
  return chain(v, (x) => {
    if (t === "bool") return x instanceof Dyn && x.t !== "bool" ? no() : code(x);
    const opt = t[0] === "o", base = opt ? t.slice(1) : t;
    if (x === null || x === undefined) return opt ? "None" : no();
    if (x instanceof Dyn) return x.t === t ? x.code : x.t === base ? `Some(${x.code})` : no();
    const c = base === "str" ? (typeof x === "string" ? `${text(x)}.to_string()` : no()) : typeof x === "number" ? String(x) : no();
    return opt ? `Some(${c})` : c;
  });
}
