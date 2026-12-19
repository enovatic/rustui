//! Du texte aux lignes colorées.

use crate::grammar::{Attributes, Frame, Grammar, Tokenizer};
use crate::languages::{ALIASES, LANGUAGES, Language};
use crate::line::{
    CodeBlockDiffKind, CodeBlockDiffSpec, CodeBlockLevel, CodeBlockLevelSpec, CodeBlockLine, CodeBlockLineSpec,
    CodeBlockThemes, CodeBlockToken, normalize_code, to_plain_lines,
};
use crate::theme::{CodeTheme, Palette};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

/// Retouche d'une ligne colorée. Reçoit la ligne et son numéro dans la source.
pub type CodeBlockTransformer = Arc<dyn Fn(&mut CodeBlockLine, usize) + Send + Sync>;

/// Mot à mettre en évidence, dans toutes les lignes ou dans certaines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeBlockWordSpec {
    pub word: String,
    /// Vide pour toutes les lignes.
    pub lines: CodeBlockLineSpec,
}

impl From<&str> for CodeBlockWordSpec {
    fn from(word: &str) -> Self {
        Self { word: word.into(), lines: CodeBlockLineSpec::default() }
    }
}

#[derive(Clone)]
pub struct CodeBlockHighlightOptions {
    /// Nom ou synonyme : `"rust"`, `"ts"`. Un langage inconnu laisse le texte sans couleur.
    pub language: Option<String>,
    pub themes: CodeBlockThemes,
    pub transformers: Vec<CodeBlockTransformer>,
    pub start_line: usize,
    pub highlighted_lines: CodeBlockLineSpec,
    pub highlighted_words: Vec<CodeBlockWordSpec>,
    pub focused_lines: CodeBlockLineSpec,
    pub diff: CodeBlockDiffSpec,
    pub line_levels: CodeBlockLevelSpec,
}

impl Default for CodeBlockHighlightOptions {
    fn default() -> Self {
        Self {
            language: None,
            themes: CodeBlockThemes::default(),
            transformers: Vec::new(),
            start_line: 1,
            highlighted_lines: CodeBlockLineSpec::default(),
            highlighted_words: Vec::new(),
            focused_lines: CodeBlockLineSpec::default(),
            diff: CodeBlockDiffSpec::default(),
            line_levels: CodeBlockLevelSpec::default(),
        }
    }
}

fn find_language(name: &str) -> Option<&'static Language> {
    let name = name.trim().to_lowercase();
    let name = ALIASES.iter().find(|(alias, _)| *alias == name).map_or(name.as_str(), |(_, name)| name);
    LANGUAGES.iter().find(|language| language.name == name)
}

/// Nom du langage que désigne `name`, s'il est disponible.
pub fn resolve_code_block_language(name: &str) -> Option<&'static str> {
    find_language(name).map(|language| language.name)
}

thread_local! {
    static GRAMMARS: RefCell<HashMap<&'static str, Rc<Grammar>>> = RefCell::default();
    static PALETTES: RefCell<HashMap<*const CodeTheme, Rc<Palette>>> = RefCell::default();
}

fn palette(theme: &'static CodeTheme) -> Rc<Palette> {
    PALETTES.with_borrow_mut(|all| {
        all.entry(std::ptr::from_ref(theme)).or_insert_with(|| Rc::new(Palette::new(theme))).clone()
    })
}

fn grammar(language: &'static Language) -> Rc<Grammar> {
    GRAMMARS.with_borrow_mut(|all| all.entry(language.name).or_insert_with(|| Rc::new(Grammar::new(language))).clone())
}

struct Colored {
    text: String,
    pieces: Vec<(usize, Attributes)>,
    /// État après la ligne.
    state: Option<Rc<Frame>>,
}

/// Coloration d'un texte qui change : les lignes déjà lues ne le sont pas de nouveau.
#[derive(Default)]
pub struct CodeBlockHighlighter {
    configured: Option<(&'static str, CodeBlockThemes)>,
    lines: Vec<Colored>,
}

impl CodeBlockHighlighter {
    pub fn highlight(&mut self, code: &str, options: &CodeBlockHighlightOptions) -> Vec<CodeBlockLine> {
        let source = normalize_code(code);
        let Some(language) = options.language.as_deref().and_then(find_language) else {
            return to_plain_lines(&source, options.start_line);
        };
        if self.configured != Some((language.name, options.themes)) {
            self.configured = Some((language.name, options.themes));
            self.lines.clear();
        }
        let kept = self.lines.iter().zip(source.split('\n')).take_while(|(line, text)| line.text == *text).count();
        self.lines.truncate(kept);
        let tokenizer = Tokenizer {
            grammar: grammar(language),
            light: palette(options.themes.light),
            dark: palette(options.themes.dark),
        };
        for text in source.split('\n').skip(kept) {
            let state = self.lines.last().and_then(|line| line.state.clone());
            // Une ligne vide ne change rien à ce qui suit.
            let (pieces, state) = if text.is_empty() {
                (Vec::new(), state)
            } else {
                let (pieces, state) = tokenizer.line(text, state.as_ref());
                (pieces, Some(state))
            };
            self.lines.push(Colored { text: text.into(), pieces, state });
        }

        let words = word_ranges(&source, &options.highlighted_words);
        let mut offset = 0;
        self.lines
            .iter()
            .enumerate()
            .map(|(i, colored)| {
                let range = offset..offset + colored.text.len();
                offset = range.end + 1;
                let mut line = CodeBlockLine {
                    tokens: mark_words(colored.tokens(), &range, &words),
                    number: options.start_line + i,
                    text: colored.text.clone(),
                    ..CodeBlockLine::default()
                };
                for transform in &options.transformers {
                    transform(&mut line, i + 1);
                }
                apply_options(&mut line, i + 1, options);
                line
            })
            .collect()
    }
}

/// Colore `code`.
pub fn highlight_code(code: &str, options: &CodeBlockHighlightOptions) -> Vec<CodeBlockLine> {
    CodeBlockHighlighter::default().highlight(code, options)
}

impl Colored {
    /// Morceaux de la ligne. Un morceau fait d'espaces rejoint le suivant.
    fn tokens(&self) -> Vec<CodeBlockToken> {
        let mut tokens = Vec::with_capacity(self.pieces.len());
        let mut chars = self.text.chars();
        let mut content = String::new();
        for (i, (start, attributes)) in self.pieces.iter().enumerate() {
            let next = self.pieces.get(i + 1).map(|(next, _)| *next);
            match next {
                Some(next) => content.extend(chars.by_ref().take(next - start)),
                None => content.push_str(chars.as_str()),
            }
            if next.is_some() && content.chars().all(char::is_whitespace) {
                continue;
            }
            tokens.push(CodeBlockToken {
                content: std::mem::take(&mut content),
                color: attributes.light.foreground.map(Into::into),
                color_dark: attributes.dark.foreground.map(Into::into),
                font_style: None,
                word: false,
            });
        }
        tokens
    }
}

/// Étendue de chaque mot à mettre en évidence. Un mot qui en recouvre un autre déjà retenu est laissé de côté.
fn word_ranges(source: &str, words: &[CodeBlockWordSpec]) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    for spec in words.iter().filter(|spec| !spec.word.is_empty()) {
        for (start, word) in source.match_indices(&spec.word) {
            let end = start + word.len();
            let wanted = spec.lines.is_empty() || spec.lines.contains(source[..start].matches('\n').count() + 1);
            if wanted && !out.iter().any(|r| start < r.end && end > r.start) {
                out.push(start..end);
            }
        }
    }
    out
}

fn mark_words(tokens: Vec<CodeBlockToken>, line: &Range<usize>, words: &[Range<usize>]) -> Vec<CodeBlockToken> {
    let inside: Vec<Range<usize>> = words
        .iter()
        .filter(|word| word.start < line.end && word.end > line.start)
        // Un mot qui occupe toute la ligne ne s'en détache pas : il n'est pas marqué.
        .filter(|word| word.start > line.start || word.end < line.end)
        .map(|word| word.start.max(line.start) - line.start..word.end.min(line.end) - line.start)
        .collect();
    if inside.is_empty() {
        return tokens;
    }
    let mut out = Vec::with_capacity(tokens.len() + inside.len() * 2);
    let mut start = 0;
    for token in tokens {
        let end = start + token.content.len();
        let edges = inside.iter().flat_map(|word| [word.start, word.end]);
        let mut cuts: Vec<usize> = edges.filter(|cut| (start + 1..end).contains(cut)).chain([start, end]).collect();
        cuts.sort_unstable();
        cuts.dedup();
        for cut in cuts.windows(2) {
            out.push(CodeBlockToken {
                content: token.content[cut[0] - start..cut[1] - start].into(),
                word: inside.iter().any(|word| word.start <= cut[0] && cut[1] <= word.end),
                ..token.clone()
            });
        }
        start = end;
    }
    out
}

fn apply_options(line: &mut CodeBlockLine, source: usize, options: &CodeBlockHighlightOptions) {
    let state = &mut line.state;
    state.highlighted |= options.highlighted_lines.contains(source);
    state.focused |= options.focused_lines.contains(source);
    if options.diff.added.contains(source) {
        state.diff = Some(CodeBlockDiffKind::Add);
    } else if options.diff.removed.contains(source) {
        state.diff = Some(CodeBlockDiffKind::Remove);
    }
    let levels = &options.line_levels;
    for (lines, level) in [
        (&levels.error, CodeBlockLevel::Error),
        (&levels.warning, CodeBlockLevel::Warning),
        (&levels.info, CodeBlockLevel::Info),
    ] {
        if lines.contains(source) {
            state.level = Some(level);
        }
    }
}
