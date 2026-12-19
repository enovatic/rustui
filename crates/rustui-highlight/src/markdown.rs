//! Sépare le texte et les blocs de code d'un message Markdown.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockMarkdownKind {
    Text,
    Code,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeBlockMarkdownPart {
    pub kind: CodeBlockMarkdownKind,
    pub content: String,
    pub language: Option<String>,
    /// Vrai pour un bloc dont la fin n'est pas encore arrivée.
    pub open: bool,
}

/// Délimiteur `` ``` `` ou `~~~`, et le langage qui le suit.
fn fence(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let (delimiter, language) = line.split_at(line.find(|c| c != mark).unwrap_or(line.len()));
    let named = language.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '#' | '-'));
    (delimiter.len() >= 3 && named).then_some((delimiter, language))
}

/// Découpe `markdown` en texte et en blocs de code. Un bloc encore ouvert à la fin est rendu avec `open`.
pub fn markdown_fences(markdown: &str) -> Vec<CodeBlockMarkdownPart> {
    let mut parts = Vec::new();
    let mut opened: Option<(&str, &str)> = None;
    let mut buffer: Vec<&str> = Vec::new();
    let mut flush = |buffer: &mut Vec<&str>, code: Option<&str>, open: bool| {
        let content = buffer.join("\n");
        buffer.clear();
        match code {
            Some(language) => parts.push(CodeBlockMarkdownPart {
                kind: CodeBlockMarkdownKind::Code,
                content,
                language: Some(language).filter(|l| !l.is_empty()).map(Into::into),
                open,
            }),
            None if content.trim().is_empty() => {}
            None => parts.push(CodeBlockMarkdownPart {
                kind: CodeBlockMarkdownKind::Text,
                content: content.trim().into(),
                language: None,
                open,
            }),
        }
    };
    for line in markdown.split('\n') {
        match (fence(line), opened) {
            (Some(found), None) => {
                flush(&mut buffer, None, false);
                opened = Some(found);
            }
            (Some((delimiter, "")), Some((opener, language))) if delimiter.starts_with(opener) => {
                flush(&mut buffer, Some(language), false);
                opened = None;
            }
            _ => buffer.push(line),
        }
    }
    flush(&mut buffer, opened.map(|(_, language)| language), opened.is_some());
    parts
}
