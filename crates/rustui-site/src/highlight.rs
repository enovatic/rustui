//! Coloration du code, faite à la génération des pages.

use std::fmt::Write;

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "const", "dyn", "else", "enum", "false", "fn", "for", "if", "impl", "in", "let", "match",
    "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "true", "type", "use", "where", "while",
];

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
}

fn end_of(rest: &str, until: impl Fn(char) -> bool) -> usize {
    rest.find(until).unwrap_or(rest.len())
}

/// Longueur du mot, traits d'union compris : `data-slot`, `attr:id` et `html_for` sont des noms d'attributs.
fn word(rest: &str) -> usize {
    end_of(rest, |c| !(c.is_alphanumeric() || c == '_'))
}

fn string(rest: &str) -> usize {
    let mut escaped = false;
    for (i, c) in rest.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return i + 1,
            _ => {}
        }
    }
    rest.len()
}

/// Rend du Rust (macro `view!` comprise), du TOML, du CSS, du HTML ou du JSON en HTML coloré.
pub fn highlight(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    let mut rest = code;
    let mut tag = false;
    while let Some(c) = rest.chars().next() {
        let next = rest[c.len_utf8()..].chars().next();
        let (len, class) = if rest.starts_with("//") {
            (end_of(rest, |c| c == '\n'), Some("c"))
        } else if rest.starts_with("r#\"") {
            (rest.find("\"#").map_or(rest.len(), |i| i + 2), Some("s"))
        } else if c == '"' {
            (string(rest), Some("s"))
        } else if rest.starts_with("#[") {
            (rest.find("]\n").map_or(rest.len(), |i| i + 1), Some("a"))
        } else if c == '@' {
            (1 + word(&rest[1..]), Some("k"))
        } else if c == '<' && next.is_some_and(|n| n.is_alphabetic() || n == '/') {
            let name = if next == Some('/') { 2 } else { 1 };
            tag = true;
            (name + word(&rest[name..]), Some("t"))
        } else if rest.starts_with("/>") || (tag && c == '>') {
            tag = false;
            (if c == '/' { 2 } else { 1 }, Some("t"))
        } else if c.is_ascii_digit() {
            (end_of(rest, |c| !(c.is_ascii_alphanumeric() || c == '.' || c == '_')), Some("n"))
        } else if c.is_alphabetic() || c == '_' {
            let len = word(rest);
            let attribute = end_of(rest, |c| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '#')));
            let name = &rest[..len];
            if tag && rest[attribute..].starts_with('=') && !rest[..attribute].contains("::") {
                (attribute, Some("a"))
            } else if rest[len..].starts_with('!') {
                (len + 1, Some("k"))
            } else if KEYWORDS.contains(&name) {
                (len, Some("k"))
            } else if c.is_uppercase() {
                (len, Some("t"))
            } else {
                (len, None)
            }
        } else {
            (c.len_utf8(), None)
        };
        match class {
            Some(class) => {
                let _ = write!(out, "<span class=\"{class}\">");
                escape(&rest[..len], &mut out);
                out.push_str("</span>");
            }
            None => escape(&rest[..len], &mut out),
        }
        rest = &rest[len..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::highlight;

    /// Le texte affiché doit rester exactement celui du fichier : c'est lui qu'on copie.
    #[test]
    fn le_texte_est_conserve() {
        for (id, _, _) in rustui_examples::EXAMPLES.iter().take(40) {
            let code = format!("{id} <A b=\"x > y\" c=move || 1 < 2>\"é & \\\" r\"</A> // fin\n#[component]\n");
            let html = highlight(&code);
            let mut text = String::new();
            let mut inside = false;
            for c in html.chars() {
                match c {
                    '<' => inside = true,
                    '>' => inside = false,
                    c if !inside => text.push(c),
                    _ => {}
                }
            }
            assert_eq!(text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"), code);
        }
    }

    #[test]
    fn balises_et_attributs_sont_distingues() {
        let html = highlight("<Button size=ButtonSize::Sm>\"Ok\"</Button>");
        assert!(html.starts_with("<span class=\"t\">&lt;Button</span> <span class=\"a\">size</span>="));
        assert!(html.contains("<span class=\"s\">\"Ok\"</span>"));
    }
}
