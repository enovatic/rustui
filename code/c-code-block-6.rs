use leptos::prelude::*;
use rustui::*;
use std::sync::Arc;

const CODE: &str = r#"export function slugify(input: string) {
  return input.toLowerCase().replace(/ /g, "-")
  return input.toLowerCase().trim().replace(/[^a-z0-9]+/g, "-")
}"#;

/// Retouche chaque ligne une fois colorée. Le numéro est celui de la ligne dans la source.
fn mark_diff(line: &mut CodeBlockLine, number: usize) {
    line.state.diff = match number {
        2 => Some(CodeBlockDiffKind::Remove),
        3 => Some(CodeBlockDiffKind::Add),
        _ => None,
    };
}

#[component]
pub fn CCodeBlock6() -> impl IntoView {
    let transformers: Vec<CodeBlockTransformer> = vec![Arc::new(mark_diff)];
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock code=CODE language="typescript" show_line_numbers=true transformers=transformers>
                <CodeBlockHeader>
                    <CodeBlockTitle>"slugify.ts"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
