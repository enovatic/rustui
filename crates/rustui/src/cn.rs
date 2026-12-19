//! Fusion de classes Tailwind, au comportement identique au paquet npm `cn`
//! (`clsx` + `tailwind-merge`) utilisé par ReUI.

use crate::tw_tables::{CONFLICTS, NODES, NONE, ORDER_SENSITIVE, POSTFIX_LOOKUP, V};
use regex_lite::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

macro_rules! re {
    ($name:ident, $pat:literal) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pat).expect("regex valide"));
    };
}

re!(ARBITRARY_VALUE, r"(?i)^\[(?:(\w[\w-]*):)?(.+)\]$");
re!(ARBITRARY_VARIABLE, r"(?i)^\((?:(\w[\w-]*):)?(.+)\)$");
re!(FRACTION, r"^\d+(?:\.\d+)?/\d+(?:\.\d+)?$");
re!(TSHIRT, r"^(\d+(\.\d+)?)?(xs|sm|md|lg|xl)$");
re!(
    LENGTH_UNIT,
    r"\d+(%|px|r?em|[sdl]?v([hwib]|min|max)|pt|pc|in|cm|mm|Q|cap|ch|ex|r?lh|cq(w|h|i|b|min|max))|\b(calc|min|max|clamp)\(.+\)|^--spacing\(.+\)|^0$"
);
re!(FONT_RELATIVE_LENGTH, r"^[+-]?(?:\d*\.)?\d+(?:[eE][+-]?\d+)?(?:r?ic|r(?:cap|ch|ex))$");
re!(
    COLOR_FUNCTION,
    r"(?i)^(rgba?|hsla?|hwb|(ok)?(lab|lch)|color-mix|color|light-dark|contrast-color|device-cmyk|--alpha)\(.+\)$"
);
re!(SHADOW, r"^(inset_)?-?((\d+)?\.?(\d+)[a-z]+|0)_-?((\d+)?\.?(\d+)[a-z]+|0)");
re!(IMAGE, r"^(url|image|image-set|cross-fade|element|(repeating-)?(linear|radial|conic)-gradient)\(.+\)$");

fn is_number(v: &str) -> bool {
    v.bytes().any(|b| b.is_ascii_digit())
        && v.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-' | b'e' | b'E'))
        && v.parse::<f64>().is_ok()
}

fn is_color_function(v: &str) -> bool {
    COLOR_FUNCTION.is_match(v)
}

fn is_length(v: &str) -> bool {
    (LENGTH_UNIT.is_match(v) || FONT_RELATIVE_LENGTH.is_match(v)) && !is_color_function(v)
}

fn arbitrary(re: &Regex, v: &str, label: fn(&str) -> bool, unlabelled: impl Fn(&str) -> bool) -> bool {
    let Some(c) = re.captures(v) else { return false };
    match c.get(1) {
        Some(l) => label(l.as_str()),
        None => unlabelled(c.get(2).map_or("", |m| m.as_str())),
    }
}

mod label {
    pub fn position(l: &str) -> bool {
        matches!(l, "position" | "percentage")
    }
    pub fn image(l: &str) -> bool {
        matches!(l, "image" | "url")
    }
    pub fn size(l: &str) -> bool {
        matches!(l, "length" | "size" | "bg-size")
    }
    pub fn length(l: &str) -> bool {
        l == "length"
    }
    pub fn number(l: &str) -> bool {
        l == "number"
    }
    pub fn family_name(l: &str) -> bool {
        l == "family-name"
    }
    pub fn weight(l: &str) -> bool {
        matches!(l, "number" | "weight")
    }
    pub fn shadow(l: &str) -> bool {
        l == "shadow"
    }
}

fn is_named_container_query(v: &str) -> bool {
    let Some(rest) = v.strip_prefix("@container") else { return false };
    ["/", "-size/", "-normal/"].iter().any(|p| rest.strip_prefix(p).is_some_and(|name| !name.is_empty()))
}

impl V {
    fn test(self, v: &str) -> bool {
        let val = &*ARBITRARY_VALUE;
        let var = &*ARBITRARY_VARIABLE;
        let (yes, no) = (|_: &str| true, |_: &str| false);
        match self {
            V::Any => true,
            V::AnyNonArbitrary => !val.is_match(v) && !var.is_match(v),
            V::ArbitraryValue => val.is_match(v),
            V::ArbitraryVariable => var.is_match(v),
            V::ArbitraryFamilyName => arbitrary(val, v, label::family_name, no),
            V::ArbitraryImage => arbitrary(val, v, label::image, |x| IMAGE.is_match(x)),
            V::ArbitraryLength => arbitrary(val, v, label::length, is_length),
            V::ArbitraryNumber => arbitrary(val, v, label::number, is_number),
            V::ArbitraryPosition => arbitrary(val, v, label::position, no),
            V::ArbitraryShadow => arbitrary(val, v, label::shadow, |x| SHADOW.is_match(x)),
            V::ArbitrarySize => arbitrary(val, v, label::size, no),
            V::ArbitraryWeight => arbitrary(val, v, label::weight, yes),
            V::ArbitraryVariableFamilyName => arbitrary(var, v, label::family_name, no),
            V::ArbitraryVariableImage => arbitrary(var, v, label::image, no),
            V::ArbitraryVariableLength => arbitrary(var, v, label::length, no),
            V::ArbitraryVariablePosition => arbitrary(var, v, label::position, no),
            V::ArbitraryVariableShadow => arbitrary(var, v, label::shadow, yes),
            V::ArbitraryVariableSize => arbitrary(var, v, label::size, no),
            V::ArbitraryVariableWeight => arbitrary(var, v, label::weight, yes),
            V::Fraction => FRACTION.is_match(v),
            V::Integer => is_number(v) && v.parse::<f64>().is_ok_and(|n| n.fract() == 0.0),
            V::NamedContainerQuery => is_named_container_query(v),
            V::Number => is_number(v),
            V::Percent => v.strip_suffix('%').is_some_and(is_number),
            V::TshirtSize => TSHIRT.is_match(v),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group<'a> {
    Known(u16),
    Property(&'a str),
}

fn lookup(rest: Option<&str>, node: u16) -> Option<u16> {
    let node = &NODES[node as usize];
    let Some(rest) = rest else {
        return (node.group != NONE).then_some(node.group);
    };
    let (head, tail) = match rest.split_once('-') {
        Some((h, t)) => (h, Some(t)),
        None => (rest, None),
    };
    if let Ok(i) = node.next.binary_search_by(|(k, _)| (*k).cmp(head))
        && let Some(g) = lookup(tail, node.next[i].1)
    {
        return Some(g);
    }
    node.validators.iter().find(|(v, _)| v.test(rest)).map(|(_, g)| *g)
}

fn group_of(class: &str) -> Option<Group<'_>> {
    if let Some(inner) = class.strip_prefix('[').and_then(|c| c.strip_suffix(']')) {
        let (prop, _) = inner.split_once(':')?;
        return (!prop.is_empty()).then_some(Group::Property(prop));
    }
    // Une classe negative (`-mt-1`) commence par un tiret qu'on ignore.
    let rest = class.strip_prefix('-').unwrap_or(class);
    lookup(Some(rest), 0).map(Group::Known)
}

struct Parsed<'a> {
    modifiers: Vec<&'a str>,
    important: bool,
    base: &'a str,
    postfix: Option<usize>,
}

fn parse(class: &str) -> Parsed<'_> {
    let b = class.as_bytes();
    let (mut modifiers, mut start, mut slash) = (Vec::new(), 0, None);
    let (mut brackets, mut parens, mut i) = (0i32, 0i32, 0);
    while i < b.len() {
        let c = b[i];
        if brackets == 0 && parens == 0 {
            if c == b':' {
                modifiers.push(&class[start..i]);
                start = i + 1;
                i += 1;
                continue;
            }
            if c == b'/' {
                slash = Some(i);
                i += 1;
                continue;
            }
        }
        match c {
            b'[' => brackets += 1,
            b']' => brackets -= 1,
            b'(' => parens += 1,
            b')' => parens -= 1,
            b'\\' => i += 1,
            b'"' | b'\'' => {
                i += 1;
                while i < b.len() && b[i] != c {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            _ => {}
        }
        i += 1;
    }
    let full = &class[start..];
    let (base, important) = match (full.strip_suffix('!'), full.strip_prefix('!')) {
        (Some(b), _) | (None, Some(b)) => (b, true),
        (None, None) => (full, false),
    };
    // Comme dans `cn` 0.3.3, la position n'est pas recalée quand le `!` est en tête.
    let postfix = slash.filter(|s| *s > start).map(|s| s - start).filter(|p| *p > 0);
    Parsed { modifiers, important, base, postfix }
}

/// Ordre canonique des variantes : alphabétique, sauf autour des variantes sensibles à l'ordre.
fn modifier_key(modifiers: &[&str], important: bool) -> String {
    let mut sorted: Vec<&str> = modifiers.to_vec();
    if sorted.len() > 1 {
        for segment in sorted.split_mut(|m| m.starts_with('[') || ORDER_SENSITIVE.contains(m)) {
            segment.sort_unstable();
        }
    }
    let mut key = sorted.join(":");
    if important {
        key.push('!');
    }
    key
}

/// Retire les classes Tailwind écrasées par une classe ultérieure.
pub fn tw_merge(classes: &str) -> String {
    let mut seen: Vec<(Cow<'_, str>, Group<'_>)> = Vec::new();
    let mut kept: Vec<&str> = Vec::new();
    for class in classes.split_whitespace().rev() {
        let p = parse(class);
        let mut has_postfix = p.postfix.is_some();
        let mut group = match p.postfix {
            Some(at) => {
                let short = p.base.get(..at).and_then(group_of);
                match short {
                    Some(Group::Known(g)) if POSTFIX_LOOKUP.contains(&g) => match group_of(p.base) {
                        Some(full) if full != Group::Known(g) => {
                            has_postfix = false;
                            Some(full)
                        }
                        _ => short,
                    },
                    _ => short,
                }
            }
            None => group_of(p.base),
        };
        if group.is_none() && has_postfix {
            group = group_of(p.base);
            has_postfix = false;
        }
        let Some(group) = group else {
            kept.push(class);
            continue;
        };
        let key = modifier_key(&p.modifiers, p.important);
        if seen.iter().any(|(k, g)| *g == group && *k == key) {
            continue;
        }
        if let Group::Known(g) = group {
            let (always, with_postfix) = CONFLICTS[g as usize];
            let extra = if has_postfix { with_postfix } else { &[] };
            for c in always.iter().chain(extra) {
                seen.push((Cow::Owned(key.clone()), Group::Known(*c)));
            }
        }
        seen.push((Cow::Owned(key), group));
        kept.push(class);
    }
    kept.reverse();
    kept.join(" ")
}

/// Assemble des fragments de classes puis les fusionne.
///
/// ```
/// use rustui::cn;
/// assert_eq!(cn!("px-2 py-1", "px-4"), "py-1 px-4");
/// ```
#[macro_export]
macro_rules! cn {
    ($($part:expr),+ $(,)?) => {
        $crate::tw_merge(&[$(::std::convert::AsRef::<str>::as_ref(&$part)),+].join(" "))
    };
}
