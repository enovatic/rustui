//! Coloration syntaxique en Rust pur, avec les grammaires et les thèmes de shiki.
//!
//! [`highlight_code`] rend un texte en lignes colorées. [`ansi_to_lines`], [`parse_unified_diff`] et
//! [`markdown_fences`] lisent la sortie d'un terminal, un `git diff` et un message Markdown.
//!
//! Chaque langage est une fonctionnalité Cargo : ne garder que ceux dont l'application se sert allège le binaire.

mod ansi;
mod grammar;
mod highlight;
mod json;
mod languages;
mod line;
mod markdown;
mod patch;
mod regex;
mod theme;
mod themes;
mod unicode;

pub use ansi::ansi_to_lines;
pub use highlight::{
    CodeBlockHighlightOptions, CodeBlockHighlighter, CodeBlockTransformer, CodeBlockWordSpec, highlight_code,
    resolve_code_block_language,
};
pub use line::{
    CodeBlockDiffKind, CodeBlockDiffSpec, CodeBlockFontStyle, CodeBlockLevel, CodeBlockLevelSpec, CodeBlockLine,
    CodeBlockLineSpec, CodeBlockLineState, CodeBlockThemes, CodeBlockToken, normalize_code, strip_notation_comments,
    to_plain_lines,
};
pub use markdown::{CodeBlockMarkdownKind, CodeBlockMarkdownPart, markdown_fences};
pub use patch::{CodeBlockPatchFile, CodeBlockPatchHunk, parse_unified_diff};
pub use theme::{CodeTheme, CodeThemeRule};
pub use themes::{CSS_VARIABLES, GITHUB_DARK, GITHUB_LIGHT};
