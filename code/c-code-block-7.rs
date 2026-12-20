use leptos::prelude::*;
use rustui::*;

const CODE: &str = "const client = createClient({
  url: process.env.DATABASE_URL,
  maxConnections: 20,
  idleTimeoutMillis: 30000,
})

await client.connect()";

#[component]
pub fn CCodeBlock7() -> impl IntoView {
    let words: Vec<CodeBlockWordSpec> = vec!["createClient".into(), "maxConnections".into()];
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock
                code=CODE
                language="typescript"
                show_line_numbers=true
                highlighted_lines=CodeBlockLineSpec::from("2-4")
                highlighted_words=words
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>"db/client.ts"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
