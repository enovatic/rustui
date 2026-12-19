use leptos::prelude::*;
use rustui::*;

/// Numéro de la première ligne de l'extrait.
const START: usize = 120;

fn code() -> String {
    let rule = |n| format!("export const rule{n} = {{ id: {n}, enabled: true }}");
    (START..START + 26).map(rule).collect::<Vec<_>>().join("\n")
}

/// Zone qui défile, réduite tant que le bloc l'est.
#[component]
fn CollapsibleArea(children: Children) -> impl IntoView {
    let expanded = use_code_block_config().expanded;
    let class = move || {
        let cap = "**:data-[slot=scroll-area-viewport]:max-h-52 **:data-[slot=scroll-area-viewport]:overflow-hidden";
        cn!("rounded-[inherit]", if expanded.get() { "" } else { cap })
    };
    view! {
        <ScrollArea class=Signal::derive(class)>
            {children()} <ScrollBar orientation=Orientation::Horizontal />
        </ScrollArea>
    }
}

#[component]
pub fn CCodeBlock10() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock code=code() language="typescript" show_line_numbers=true start_line=START max_lines=8>
                <CodeBlockHeader>
                    <CodeBlockTitle>"rules.generated.ts"</CodeBlockTitle>
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
                <CollapsibleArea>
                    <CodeBlockContent />
                </CollapsibleArea>
                <CodeBlockExpandButton />
            </CodeBlock>
        </div>
    }
}
