use leptos::prelude::*;
use rustui::*;

const SOURCE: &str = "def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a";

const KEYWORDS: [&str; 4] = ["def", "for", "in", "return"];

/// N'importe quel outil peut produire ces lignes ; ici, seuls les mots-clés ont une couleur.
fn lines() -> Vec<CodeBlockLine> {
    let mut lines = to_plain_lines(SOURCE, 1);
    for line in &mut lines {
        line.tokens = tokens(&line.text);
    }
    lines
}

fn tokens(text: &str) -> Vec<CodeBlockToken> {
    let mut tokens = Vec::new();
    let mut plain = String::new();
    for piece in text.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let word = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
        if KEYWORDS.contains(&word) {
            if !plain.is_empty() {
                tokens.push(plain.as_str().into());
                plain.clear();
            }
            tokens.push(CodeBlockToken {
                content: word.into(),
                color: Some("#cf222e".into()),
                color_dark: Some("#ff7b72".into()),
                ..Default::default()
            });
            plain.push_str(&piece[word.len()..]);
        } else {
            plain.push_str(piece);
        }
    }
    if !plain.is_empty() {
        tokens.push(plain.as_str().into());
    }
    tokens
}

#[component]
pub fn CCodeBlock15() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock lines=lines() show_line_numbers=true label="Python code">
                <CodeBlockHeader>
                    <CodeBlockTitle>"fib.py"</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        <span class="text-muted-foreground text-xs">"No shiki on the client"</span>
                        <CodeBlockCopyButton value=SOURCE />
                    </div>
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
