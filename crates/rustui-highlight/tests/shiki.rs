//! Mêmes morceaux et mêmes couleurs que shiki, sur un extrait par langage.
//! `tests/expected.txt` est écrit par `tools/parity/highlight.mjs --write`.

use rustui_highlight::{
    CodeBlockDiffKind, CodeBlockHighlightOptions, CodeBlockHighlighter, CodeBlockLevel, CodeBlockLineSpec,
    CodeBlockMarkdownKind, ansi_to_lines, highlight_code, markdown_fences, parse_unified_diff, strip_notation_comments,
};

/// Parties `=== nom` d'un fichier.
fn parts(text: &str) -> Vec<(String, String)> {
    let text = text.replace('\r', "");
    let parts = text.strip_prefix("=== ").expect("un titre au début").split("\n=== ");
    parts
        .map(|part| part.split_once('\n').expect("un contenu"))
        .map(|(name, body)| (name.into(), body.into()))
        .collect()
}

fn options(language: &str) -> CodeBlockHighlightOptions {
    CodeBlockHighlightOptions { language: Some(language.into()), ..Default::default() }
}

fn color(color: &Option<std::borrow::Cow<'static, str>>) -> String {
    color.as_deref().unwrap_or("").into()
}

#[test]
#[cfg(feature = "default")]
fn same_tokens_as_shiki() {
    let samples = parts(include_str!("samples.txt"));
    let expected = parts(include_str!("expected.txt"));
    assert_eq!(samples.len(), 29);
    for ((language, code), (_, expected)) in samples.iter().zip(&expected) {
        let lines = highlight_code(code.trim_end_matches('\n'), &options(language));
        for (i, (line, expected)) in lines.iter().zip(expected.split('\n')).enumerate() {
            let tokens =
                line.tokens.iter().map(|t| [t.content.clone(), color(&t.color), color(&t.color_dark)].join("\u{1}"));
            assert_eq!(tokens.collect::<Vec<_>>().join("\u{2}"), expected, "{language}, ligne {}", i + 1);
        }
    }
}

#[test]
#[cfg(feature = "rust")]
fn growing_text_is_the_same_as_the_whole() {
    let code = "fn main() {\n    /* a\n    b */ let x = \"é\";\n}\n";
    let mut highlighter = CodeBlockHighlighter::default();
    let mut last = Vec::new();
    for end in (0..=code.len()).filter(|end| code.is_char_boundary(*end)) {
        last = highlighter.highlight(&code[..end], &options("rs"));
    }
    assert_eq!(last, highlight_code(code, &options("rust")));
}

#[test]
#[cfg(feature = "typescript")]
fn marks_words_inside_tokens() {
    let options = CodeBlockHighlightOptions {
        highlighted_words: vec!["total".into()],
        highlighted_lines: "1-2".into(),
        ..options("ts")
    };
    let lines = highlight_code("total\nlet subtotal = total", &options);
    // Un mot qui occupe toute la ligne n'est pas marqué.
    assert!(lines[0].tokens.iter().all(|token| !token.word));
    let marked: Vec<_> = lines[1].tokens.iter().filter(|token| token.word).map(|token| token.content.trim()).collect();
    assert_eq!(marked, ["total", "total"]);
    assert!(lines.iter().all(|line| line.state.highlighted));
}

#[test]
fn reads_line_specs() {
    let spec = CodeBlockLineSpec::from("2-4, 7,x,9-8,0");
    assert_eq!((0..12).filter(|line| spec.contains(*line)).collect::<Vec<_>>(), [2, 3, 4, 7]);
}

#[test]
fn reads_terminal_output() {
    let lines = ansi_to_lines("\u{1b}[1;32mok\u{1b}[0m fini\u{1b}[2K\n\u{1b}[38;5;208mx\u{1b}[48;2;1;2;3my", 5);
    assert_eq!((lines[0].text.as_str(), lines[0].tokens.len(), lines[1].number), ("ok fini", 2, 6));
    assert_eq!(lines[0].tokens[0].color.as_deref(), Some("var(--code-ansi-green, #16a34a)"));
    assert_eq!(lines[1].tokens[1].color.as_deref(), Some("#ff8700"));
}

#[test]
fn reads_a_patch() {
    let patch = "diff --git a/a.ts b/a.ts\nindex 1..2 100644\n--- a/a.ts\n+++ b/a.ts\n@@ -9,2 +9,3 @@ fn\n un\n-deux\n+trois\n+quatre\n";
    let files = parse_unified_diff(patch);
    assert_eq!((files.len(), files[0].added, files[0].removed), (1, 2, 1));
    let gutters: Vec<_> = files[0].lines.iter().map(|line| line.gutter.as_deref().unwrap()).collect();
    assert_eq!(gutters, [" ·  ·", " 9  9", "10   ", "   10", "   11", "11 12"]);
    assert_eq!(files[0].lines[0].state.level, Some(CodeBlockLevel::Info));
    assert_eq!(files[0].lines[2].state.diff, Some(CodeBlockDiffKind::Remove));
}

#[test]
fn splits_markdown() {
    let parts = markdown_fences("Voici :\n\n````md\n```js\n````\nfin\n~~~rust\nfn");
    let seen: Vec<_> =
        parts.iter().map(|p| (p.kind == CodeBlockMarkdownKind::Code, p.content.as_str(), p.open)).collect();
    assert_eq!(seen, [(false, "Voici :", false), (true, "```js", false), (false, "fin", false), (true, "fn", true)]);
}

#[test]
fn removes_notation() {
    let code = "a // [!code ++]\nb <!-- [!code focus] -->\nc [!code]";
    assert_eq!(strip_notation_comments(code), "a\nb\nc [!code]");
}
