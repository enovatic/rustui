use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export function Hero({ headline, snippet }: HeroProps) {
  const seats = useSeatCount()

  return (
    <section className="dark bg-background py-24">
      <h1 className="text-4xl font-semibold">{headline}</h1>
      <img src={cover} />
      <pre className="overflow-x-auto">{snippet}</pre>
      <CodeBlock code={snippet} language="tsx" showLineNumbers />
      <a onClick={goToPricing}>Start free</a>
      <p>{seats} seats claimed</p>
    </section>
  )
}"#;

#[component]
pub fn CCodeBlock20() -> impl IntoView {
    // La classe `dark` suffit : toutes les couleurs du bloc viennent du thème qui l'entoure.
    view! {
        <div class="dark w-full max-w-2xl">
            <CodeBlock
                code=CODE
                language="tsx"
                show_line_numbers=true
                highlighted_lines=CodeBlockLineSpec::from([5])
                highlighted_words=vec![CodeBlockWordSpec::from("useSeatCount")]
                diff=CodeBlockDiffSpec { added: [9].into(), removed: [8].into() }
                line_levels=CodeBlockLevelSpec { error: [10].into(), warning: [7].into(), info: [11].into() }
            >
                <CodeBlockHeader>
                    <span aria-hidden="true" class="flex shrink-0 items-center gap-1.5">
                        <span class="size-2.5 rounded-full bg-[#ff5f57]" />
                        <span class="size-2.5 rounded-full bg-[#febc2e]" />
                        <span class="size-2.5 rounded-full bg-[#28c840]" />
                    </span>
                    <CodeBlockTitle class="ml-1">"hero.tsx"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
