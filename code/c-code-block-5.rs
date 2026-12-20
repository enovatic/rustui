use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export function getCacheKey(request: Request) {
  const url = new URL(request.url)
  return url.href
  url.searchParams.delete("utm_source")
  url.searchParams.delete("utm_medium")
  url.searchParams.sort()
  return url.toString()
}"#;

#[component]
pub fn CCodeBlock5() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock
                code=CODE
                language="typescript"
                show_line_numbers=true
                diff=CodeBlockDiffSpec { added: "4-7".into(), removed: [3].into() }
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>"lib/cache-key.ts"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
