use leptos::prelude::*;
use rustui::*;

const CODE: &str = "function applyDiscount(order: Order) {
  if (order.coupon) {
    const rate = COUPONS[order.coupon]
    order.total = order.total * (1 - rate)
  }
  return order
}";

/// Les lignes choisies ne se suivent pas forcément : seul leur nombre est juste.
fn describe(lines: &[usize]) -> String {
    match lines {
        [] => "Select lines to ask about them".into(),
        [line] => format!("Ask about line {line}"),
        lines => format!("Ask about {} lines", lines.len()),
    }
}

#[component]
pub fn CCodeBlock12() -> impl IntoView {
    let selected = RwSignal::new(Vec::<usize>::new());
    let is_empty = Memo::new(move |_| selected.read().is_empty());
    let count = move || {
        (!is_empty.get()).then(|| {
            view! { <Badge variant=BadgeVariant::PrimaryLight>{move || selected.read().len()} " selected"</Badge> }
        })
    };
    let clear = move || {
        (!is_empty.get()).then(|| {
            view! {
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    on:click=move |_| selected.set(Vec::new())
                >
                    "Clear"
                </Button>
            }
        })
    };
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3">
            <CodeBlock
                code=CODE
                language="typescript"
                show_line_numbers=true
                selectable=true
                selected_lines=selected
                on_selected_lines_change=move |lines| selected.set(lines)
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>"discount.ts"</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        {count}
                        <span class="text-muted-foreground text-xs">"Click a line, shift-click to extend"</span>
                    </div>
                </CodeBlockHeader>
            </CodeBlock>
            <div class="flex items-center gap-2">
                <Button size=ButtonSize::Sm disabled=is_empty>
                    {move || describe(&selected.read())}
                </Button>
                {clear}
            </div>
        </div>
    }
}
