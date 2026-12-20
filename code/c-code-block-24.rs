use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const BROKEN: &str = "export function totalDue(invoice: Invoice) {
  const lines = invoice.lines.map((line) => line.amount)
  const subtotal = lines.reduce((sum, amount) => sum + amount)
  return subtotal + invoice.tax
}";

const PATCHED: &str = "export function totalDue(invoice: Invoice) {
  const lines = invoice.lines.map((line) => line.amount)
  const subtotal = lines.reduce((sum, amount) => sum + amount, 0)
  return subtotal + invoice.tax
}";

#[component]
pub fn CCodeBlock24() -> impl IntoView {
    let is_fixed = RwSignal::new(false);
    let levels = move || {
        let error = if is_fixed.get() { CodeBlockLineSpec::default() } else { [3].into() };
        CodeBlockLevelSpec { error, ..Default::default() }
    };
    let status = move || {
        if !is_fixed.get() {
            return view! { <Badge variant=BadgeVariant::DestructiveLight>"Empty array crashes reduce"</Badge> }
                .into_any();
        }
        view! {
            <Badge variant=BadgeVariant::SuccessLight>"Patch applied"</Badge>
            <Button size=ButtonSize::Xs variant=ButtonVariant::Ghost on:click=move |_| is_fixed.set(false)>
                "Undo"
            </Button>
        }
        .into_any()
    };
    let fix = move |active: CodeBlockActiveLine| {
        (active.state.level == Some(CodeBlockLevel::Error)).then(|| {
            view! {
                <Button size=ButtonSize::Xs on:click=move |_| is_fixed.set(true)>
                    <Icon icon=lucide::SPARKLES_ICON />
                    "Fix with AI"
                </Button>
            }
        })
    };
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock
                code=Signal::derive(move || if is_fixed.get() { PATCHED } else { BROKEN }.to_string())
                language="typescript"
                show_line_numbers=true
                line_levels=Signal::derive(levels)
            >
                <CodeBlockHeader>
                    <CodeBlockTitle>"invoice.ts"</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">{status}</div>
                </CodeBlockHeader>
                <CodeBlockLineActions children=fix />
            </CodeBlock>
        </div>
    }
}
