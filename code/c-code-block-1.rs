use leptos::prelude::*;
use rustui::*;

const CODE: &str = "export function useTotals(items: Item[]) {
  return useMemo(() => {
    const subtotal = items.reduce((sum, item) => sum + item.price, 0)
    const tax = Math.round(subtotal * 0.2)
    return { subtotal, tax, total: subtotal + tax }
  }, [items])
}";

#[component]
pub fn CCodeBlock1() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock code=CODE language="typescript" show_line_numbers=true>
                <CodeBlockHeader>
                    <CodeBlockTitle>"use-totals.ts"</CodeBlockTitle>
                    <CodeBlockLanguage />
                    <CodeBlockCopyButton class="ml-auto" />
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
