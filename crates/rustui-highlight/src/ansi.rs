//! Lecture de la sortie colorée d'un terminal.

use crate::line::{CodeBlockFontStyle, CodeBlockLine, CodeBlockToken, normalize_code};
use std::borrow::Cow;

/// Nom de chaque couleur du terminal, et sa valeur en mode clair puis en mode sombre.
const SLOTS: [(&str, &str, &str); 16] = [
    ("black", "#3f3f46", "#a1a1aa"),
    ("red", "#dc2626", "#f87171"),
    ("green", "#16a34a", "#4ade80"),
    ("yellow", "#a16207", "#facc15"),
    ("blue", "#2563eb", "#60a5fa"),
    ("magenta", "#9333ea", "#c084fc"),
    ("cyan", "#0891b2", "#22d3ee"),
    ("white", "#71717a", "#e4e4e7"),
    ("bright-black", "#52525b", "#71717a"),
    ("bright-red", "#ef4444", "#fca5a5"),
    ("bright-green", "#22c55e", "#86efac"),
    ("bright-yellow", "#ca8a04", "#fde047"),
    ("bright-blue", "#3b82f6", "#93c5fd"),
    ("bright-magenta", "#a855f7", "#d8b4fe"),
    ("bright-cyan", "#06b6d4", "#67e8f9"),
    ("bright-white", "#a1a1aa", "#fafafa"),
];

type Color = Cow<'static, str>;

#[derive(Default)]
struct Style {
    color: Option<(Color, Color)>,
    bold: bool,
    italic: bool,
    underline: bool,
}

/// Couleur de la palette à 256 entrées.
fn indexed(index: usize) -> Color {
    match index {
        0..16 => SLOTS[index].2.into(),
        16..232 => {
            let level = |n: usize| [0, 95, 135, 175, 215, 255][n % 6];
            let n = index - 16;
            format!("#{:02x}{:02x}{:02x}", level(n / 36), level(n / 6), level(n)).into()
        }
        _ => {
            let gray = 8 + (index.min(255) - 232) * 10;
            format!("#{gray:02x}{gray:02x}{gray:02x}").into()
        }
    }
}

fn slot(slot: usize) -> Option<(Color, Color)> {
    let (name, light, dark) = SLOTS[slot];
    Some((format!("var(--code-ansi-{name}, {light})").into(), format!("var(--code-ansi-{name}, {dark})").into()))
}

impl Style {
    fn apply(&mut self, codes: &str) {
        let codes: Vec<usize> = codes.split(';').map(|code| code.parse().unwrap_or(0)).collect();
        let at = |i: usize| codes.get(i).copied().unwrap_or(0);
        let mut i = 0;
        while i < codes.len() {
            match codes[i] {
                0 => *self = Self::default(),
                1 => self.bold = true,
                3 => self.italic = true,
                4 => self.underline = true,
                22 => self.bold = false,
                23 => self.italic = false,
                24 => self.underline = false,
                code @ 30..=37 => self.color = slot(code - 30),
                code @ (38 | 48) if matches!(at(i + 1), 2 | 5) => {
                    let short = at(i + 1) == 5;
                    // Les fonds ne sont pas rendus : le bloc a le sien.
                    if code == 38 {
                        let color: Color = if short {
                            indexed(at(i + 2))
                        } else {
                            format!("#{:02x}{:02x}{:02x}", at(i + 2), at(i + 3), at(i + 4)).into()
                        };
                        self.color = Some((color.clone(), color));
                    }
                    i += if short { 2 } else { 4 };
                }
                39 => self.color = None,
                code @ 90..=97 => self.color = slot(code - 82),
                _ => {}
            }
            i += 1;
        }
    }

    fn token(&self, content: &str) -> CodeBlockToken {
        let font_style = if self.bold {
            Some(CodeBlockFontStyle::Bold)
        } else if self.italic {
            Some(CodeBlockFontStyle::Italic)
        } else {
            self.underline.then_some(CodeBlockFontStyle::Underline)
        };
        let (color, color_dark) = self.color.clone().unzip();
        CodeBlockToken { content: content.into(), color, color_dark, font_style, word: false }
    }
}

/// Séquence de terminal qui suit le caractère d'échappement : sa longueur, et ses codes si elle change la couleur.
fn sequence(text: &str) -> Option<(usize, Option<&str>)> {
    if let Some(rest) = text.strip_prefix('[') {
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != ';').unwrap_or(rest.len());
        if rest[end..].starts_with('m') {
            return Some((end + 2, Some(&rest[..end])));
        }
        let end = rest.find(|c: char| !c.is_ascii_digit() && !matches!(c, ';' | '?'))?;
        return rest[end..].starts_with(|c: char| c.is_ascii_alphabetic()).then_some((end + 2, None));
    }
    if let Some(rest) = text.strip_prefix(']') {
        let end = rest.find('\u{7}').map(|i| i + 1);
        let other = rest.find("\u{1b}\\").map(|i| i + 2);
        return end.or(other).map(|end| (end + 1, None));
    }
    let mut chars = text.chars();
    let charset = matches!(chars.next(), Some('(' | ')'))
        && chars.next().is_some_and(|c| c.is_ascii_digit() || matches!(c, 'A' | 'B'));
    charset.then_some((2, None))
}

/// Lignes d'une sortie de terminal. Les couleurs, le gras, l'italique et le souligné sont gardés ; les autres
/// séquences sont retirées.
pub fn ansi_to_lines(text: &str, start_line: usize) -> Vec<CodeBlockLine> {
    let text = normalize_code(text);
    // Une séquence sans rapport avec la couleur peut contenir un retour à la ligne : elle part en premier.
    let mut clean = String::with_capacity(text.len());
    let mut rest = &*text;
    while let Some(i) = rest.find('\u{1b}') {
        clean.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        match sequence(rest) {
            Some((length, None)) => rest = &rest[length..],
            _ => clean.push('\u{1b}'),
        }
    }
    clean.push_str(rest);
    clean.split('\n').enumerate().map(|(i, raw)| line(raw, start_line + i)).collect()
}

fn line(raw: &str, number: usize) -> CodeBlockLine {
    let mut line = CodeBlockLine { number, ..CodeBlockLine::default() };
    let mut style = Style::default();
    // Début du texte pas encore rendu, et de ce qui reste à examiner.
    let (mut start, mut pos) = (0, 0);
    let mut flush = |style: &Style, content: &str| {
        if !content.is_empty() {
            line.text.push_str(content);
            line.tokens.push(style.token(content));
        }
    };
    while let Some(i) = raw[pos..].find('\u{1b}') {
        let escape = pos + i;
        pos = escape + 1;
        if let Some((length, Some(codes))) = sequence(&raw[pos..]) {
            flush(&style, &raw[start..escape]);
            style.apply(codes);
            pos += length;
            start = pos;
        }
    }
    flush(&style, &raw[start..]);
    line
}
