//! Lecture d'un `git diff`.

use crate::line::{CodeBlockDiffKind, CodeBlockLevel, CodeBlockLine, CodeBlockLineState, normalize_code};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBlockPatchFile {
    pub file: String,
    /// Lignes inchangées, retirées et ajoutées, avec leurs deux numéros dans la marge.
    pub lines: Vec<CodeBlockLine>,
    pub added: usize,
    pub removed: usize,
    pub hunks: Vec<CodeBlockPatchHunk>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeBlockPatchHunk {
    pub header: String,
    /// Ligne de `lines` où la partie commence, la première portant le numéro 1.
    pub at: usize,
}

const HEADERS: [&str; 9] =
    ["---", "index ", "old mode", "new mode", "new file", "deleted file", "similarity", "rename ", "Binary "];

struct Hunk<'a> {
    old: (usize, usize),
    new: (usize, usize),
    title: &'a str,
}

/// `@@ -12,3 +14,9 @@ titre`
fn hunk(line: &str) -> Option<Hunk<'_>> {
    let (ranges, title) = line.strip_prefix("@@ -")?.split_once(" @@")?;
    let (old, new) = ranges.split_once(" +")?;
    let range = |text: &str| {
        let (start, length) = text.split_once(',').unwrap_or((text, "0"));
        Some((start.parse().ok()?, length.parse().ok()?))
    };
    Some(Hunk { old: range(old)?, new: range(new)?, title: title.trim() })
}

fn file_name(line: &str) -> Option<&str> {
    let name = match line.strip_prefix("diff --git a/") {
        Some(rest) => &rest[rest.rfind(" b/")? + 3..],
        None => {
            let name = line.strip_prefix("+++ ")?;
            name.strip_prefix("b/").filter(|name| !name.is_empty()).unwrap_or(name)
        }
    };
    (!name.is_empty()).then_some(name)
}

impl CodeBlockPatchFile {
    fn push(&mut self, text: &str, state: CodeBlockLineState, gutter: String) {
        self.lines.push(CodeBlockLine {
            tokens: vec![text.into()],
            number: self.lines.len() + 1,
            text: text.into(),
            state,
            gutter: Some(gutter),
        });
    }
}

/// Un élément par fichier du `git diff`.
pub fn parse_unified_diff(patch: &str) -> Vec<CodeBlockPatchFile> {
    let mut files: Vec<CodeBlockPatchFile> = Vec::new();
    let (mut old, mut new, mut width) = (0, 0, 4);
    for raw in normalize_code(patch).split('\n') {
        if let Some(name) = file_name(raw) {
            if name != "/dev/null" && files.last().is_none_or(|file| file.file != name) {
                files.push(CodeBlockPatchFile { file: name.into(), ..CodeBlockPatchFile::default() });
            }
            continue;
        }
        if HEADERS.iter().any(|header| raw.starts_with(header)) {
            continue;
        }
        let Some(file) = files.last_mut() else { continue };
        let changed = |kind| CodeBlockLineState { diff: Some(kind), ..CodeBlockLineState::default() };
        if let Some(hunk) = hunk(raw) {
            (old, new) = (hunk.old.0, hunk.new.0);
            let digits = |(start, length): (usize, usize)| (start + length).to_string().len();
            width = digits(hunk.old).max(digits(hunk.new)).max(2);
            file.hunks.push(CodeBlockPatchHunk { header: raw.into(), at: file.lines.len() + 1 });
            let state = CodeBlockLineState { level: Some(CodeBlockLevel::Info), ..CodeBlockLineState::default() };
            let title = if hunk.title.is_empty() { raw } else { hunk.title };
            file.push(title, state, format!("{0:>width$} {0:>width$}", "·"));
        } else if let Some(text) = raw.strip_prefix('+') {
            file.push(text, changed(CodeBlockDiffKind::Add), format!("{:>width$} {new:>width$}", ""));
            new += 1;
            file.added += 1;
        } else if let Some(text) = raw.strip_prefix('-') {
            file.push(text, changed(CodeBlockDiffKind::Remove), format!("{old:>width$} {:>width$}", ""));
            old += 1;
            file.removed += 1;
        } else if raw.starts_with(' ') || (raw.is_empty() && !file.lines.is_empty()) {
            let text = raw.get(1..).unwrap_or("");
            file.push(text, CodeBlockLineState::default(), format!("{old:>width$} {new:>width$}"));
            old += 1;
            new += 1;
        }
    }
    files
}
