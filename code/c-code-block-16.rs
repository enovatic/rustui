use leptos::prelude::*;
use rustui::*;

const BEFORE: &str = "function total(items) {
  let sum = 0
  for (let i = 0; i < items.length; i++) {
    sum = sum + items[i].price
  }
  return sum
}";
const AFTER: &str = "const total = (items) =>
  items.reduce((sum, item) => sum + item.price, 0)";

#[component]
pub fn CCodeBlock16() -> impl IntoView {
    let panel = |title: &'static str, code: &'static str| {
        view! {
            <FramePanel class="p-0!">
                <CodeBlock code=code language="typescript" variant=CodeBlockVariant::Ghost show_line_numbers=true>
                    <CodeBlockHeader>
                        <CodeBlockTitle>{title}</CodeBlockTitle>
                        <CodeBlockCopyButton class="ml-auto" />
                    </CodeBlockHeader>
                </CodeBlock>
            </FramePanel>
        }
    };
    view! { <Frame class="w-full max-w-2xl">{panel("Before", BEFORE)} {panel("After", AFTER)}</Frame> }
}
