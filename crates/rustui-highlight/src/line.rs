//! Lignes prêtes à afficher, et façons de désigner des lignes.

use crate::{CodeTheme, GITHUB_DARK, GITHUB_LIGHT};
use std::borrow::Cow;

/// Morceau d'une ligne, d'une seule couleur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBlockToken {
    pub content: String,
    pub color: Option<Cow<'static, str>>,
    pub color_dark: Option<Cow<'static, str>>,
    pub font_style: Option<CodeBlockFontStyle>,
    /// Fait partie d'un mot à mettre en évidence.
    pub word: bool,
}

impl From<&str> for CodeBlockToken {
    fn from(content: &str) -> Self {
        Self { content: content.into(), ..Self::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockFontStyle {
    Italic,
    Bold,
    Underline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockDiffKind {
    Add,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockLevel {
    Error,
    Warning,
    Info,
}

/// Présentation d'une ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockLineState {
    pub highlighted: bool,
    pub diff: Option<CodeBlockDiffKind>,
    pub focused: bool,
    pub level: Option<CodeBlockLevel>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBlockLine {
    pub tokens: Vec<CodeBlockToken>,
    /// Numéro affiché, décalé par la première ligne demandée.
    pub number: usize,
    pub text: String,
    pub state: CodeBlockLineState,
    /// Remplace le numéro dans la marge.
    pub gutter: Option<String>,
}

/// Lignes de la source, la première portant le numéro 1 : `"2-4,7"` ou `[2, 3, 4, 7]`.
///
/// Une partie illisible est ignorée.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockLineSpec(Vec<(usize, usize)>);

impl CodeBlockLineSpec {
    pub fn contains(&self, line: usize) -> bool {
        self.0.iter().any(|(start, end)| (*start..=*end).contains(&line))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<&str> for CodeBlockLineSpec {
    fn from(spec: &str) -> Self {
        let number = |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse::<usize>().ok()).flatten();
        let range = |part: &str| {
            let (start, end) = match part.split_once('-') {
                Some((start, end)) => (number(start.trim_end())?, number(end.trim_start())?),
                None => (number(part)?, number(part)?),
            };
            (start > 0 && end >= start).then_some((start, end))
        };
        Self(spec.split(',').filter_map(|part| range(part.trim())).collect())
    }
}

impl From<String> for CodeBlockLineSpec {
    fn from(spec: String) -> Self {
        spec.as_str().into()
    }
}

impl From<&[usize]> for CodeBlockLineSpec {
    fn from(lines: &[usize]) -> Self {
        lines.iter().copied().collect()
    }
}

impl From<Vec<usize>> for CodeBlockLineSpec {
    fn from(lines: Vec<usize>) -> Self {
        lines.into_iter().collect()
    }
}

impl<const N: usize> From<[usize; N]> for CodeBlockLineSpec {
    fn from(lines: [usize; N]) -> Self {
        lines.into_iter().collect()
    }
}

impl FromIterator<usize> for CodeBlockLineSpec {
    fn from_iter<T: IntoIterator<Item = usize>>(lines: T) -> Self {
        Self(lines.into_iter().filter(|line| *line > 0).map(|line| (line, line)).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockDiffSpec {
    pub added: CodeBlockLineSpec,
    pub removed: CodeBlockLineSpec,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockLevelSpec {
    pub error: CodeBlockLineSpec,
    pub warning: CodeBlockLineSpec,
    pub info: CodeBlockLineSpec,
}

/// Thèmes du mode clair et du mode sombre.
#[derive(Clone, Copy, Debug)]
pub struct CodeBlockThemes {
    pub light: &'static CodeTheme,
    pub dark: &'static CodeTheme,
}

impl Default for CodeBlockThemes {
    fn default() -> Self {
        Self { light: &GITHUB_LIGHT, dark: &GITHUB_DARK }
    }
}

impl PartialEq for CodeBlockThemes {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.light, other.light) && std::ptr::eq(self.dark, other.dark)
    }
}

/// Ramène les fins de ligne à `\n`.
pub fn normalize_code(code: &str) -> Cow<'_, str> {
    if code.contains('\r') { code.replace("\r\n", "\n").replace('\r', "\n").into() } else { code.into() }
}

/// Lignes sans couleur.
pub fn to_plain_lines(code: &str, start_line: usize) -> Vec<CodeBlockLine> {
    normalize_code(code)
        .split('\n')
        .enumerate()
        .map(|(i, text)| CodeBlockLine {
            tokens: if text.is_empty() { Vec::new() } else { vec![text.into()] },
            number: start_line + i,
            text: text.into(),
            ..CodeBlockLine::default()
        })
        .collect()
}

/// Retire les commentaires `[!code …]` en fin de ligne, pour que la copie ne les contienne pas.
pub fn strip_notation_comments(code: &str) -> String {
    code.split('\n').map(|line| without_notation(line).unwrap_or(line)).collect::<Vec<_>>().join("\n")
}

fn without_notation(line: &str) -> Option<&str> {
    let body = line.trim_end();
    let body = ["-->", "*/"].iter().find_map(|close| body.strip_suffix(close)).unwrap_or(body);
    let body = body.trim_end().strip_suffix(']')?;
    let start = body.rfind("[!code")?;
    if body[start..].contains(']') {
        return None;
    }
    let before = body[..start].trim_end();
    ["<!--", "//", "/*", "--", "#", ";", "%"].iter().find_map(|open| before.strip_suffix(open)).map(str::trim_end)
}
