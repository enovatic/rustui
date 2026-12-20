use leptos::prelude::*;
use rustui::*;

/// Couleur en mode clair, puis en mode sombre.
type Color = Option<(&'static str, &'static str)>;

const OK: Color = Some(("#1a7f37", "#3fb950"));
const ERR: Color = Some(("#cf222e", "#f85149"));
const DIM: Color = Some(("#59636e", "#8b949e"));
const CYAN: Color = Some(("#0969da", "#58a6ff"));

const ROWS: [&[(&str, Color)]; 11] = [
    &[("$ ", DIM), ("vitest run", None)],
    &[("RUN ", CYAN), ("v4.1.9 ", DIM), ("~/acme/web", DIM)],
    &[],
    &[("✓ ", OK), ("tests/checkout.test.ts ", None), ("(12 tests) 84ms", DIM)],
    &[("✓ ", OK), ("tests/pricing.test.ts ", None), ("(9 tests) 41ms", DIM)],
    &[("✗ ", ERR), ("tests/session.test.ts ", None), ("(1 failed) 102ms", DIM)],
    &[],
    &[("FAIL ", ERR), ("session refresh keeps the device id", None)],
    &[("  expected ", DIM), ("\"dev_4812\"", OK), (" to equal ", DIM), ("\"dev_4811\"", ERR)],
    &[],
    &[("Tests ", DIM), ("1 failed", ERR), (" | ", DIM), ("21 passed", OK), (" (22)", DIM)],
];

fn line((index, row): (usize, &[(&'static str, Color)])) -> CodeBlockLine {
    let token = |&(content, color): &(&'static str, Color)| CodeBlockToken {
        content: content.into(),
        color: color.map(|(light, _)| light.into()),
        color_dark: color.map(|(_, dark)| dark.into()),
        ..Default::default()
    };
    CodeBlockLine {
        number: index + 1,
        text: row.iter().map(|(content, _)| *content).collect(),
        tokens: row.iter().map(token).collect(),
        ..Default::default()
    }
}

#[component]
pub fn CCodeBlock21() -> impl IntoView {
    let lines: Vec<CodeBlockLine> = ROWS.into_iter().enumerate().map(line).collect();
    let raw = lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join("\n");
    view! {
        <div class="dark w-full max-w-2xl">
            <CodeBlock lines=lines label="Test run output">
                <CodeBlockHeader>
                    <CodeBlockTitle>"vitest"</CodeBlockTitle>
                    <CodeBlockCopyButton value=raw class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
