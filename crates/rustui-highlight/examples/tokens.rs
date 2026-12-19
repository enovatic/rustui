//! Écrit les morceaux colorés de chaque fichier, pour les comparer à ceux de shiki (`tools/parity/highlight.mjs`).
//! Lit sur l'entrée standard des lignes `langage<TAB>fichier`.

use rustui_highlight::{CodeBlockHighlightOptions, highlight_code};
use std::io::{BufWriter, Write};
use std::time::Instant;

fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for entry in std::io::stdin().lines().map_while(Result::ok) {
        let Some((language, path)) = entry.split_once('\t') else { continue };
        let code = std::fs::read_to_string(path).unwrap_or_default();
        let options = CodeBlockHighlightOptions { language: Some(language.into()), ..Default::default() };
        let start = Instant::now();
        let lines = highlight_code(&code, &options);
        writeln!(out, "# {language}\t{path}\t{}", start.elapsed().as_millis()).unwrap();
        for line in lines {
            let tokens = line.tokens.iter().map(|t| {
                format!(
                    "{}\u{1}{}\u{1}{}",
                    t.content,
                    t.color.as_deref().unwrap_or(""),
                    t.color_dark.as_deref().unwrap_or("")
                )
            });
            writeln!(out, "{}", tokens.collect::<Vec<_>>().join("\u{2}")).unwrap();
        }
    }
}
