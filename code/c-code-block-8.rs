use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export async function checkout(cart: Cart) {
  const totals = computeTotals(cart)

  const session = await payments.createSession({
    amount: totals.total,
    currency: cart.currency,
  })

  await audit.record("checkout.started", session.id)
  return session
}"#;

const STEPS: [(&str, &str); 3] = [("Totals", "2"), ("Payment session", "4-7"), ("Audit", "9-10")];

#[component]
pub fn CCodeBlock8() -> impl IntoView {
    let step = RwSignal::new(0);
    let button = move |(index, (label, _)): (usize, (&'static str, &'static str))| {
        let variant =
            Signal::derive(move || if step.get() == index { ButtonVariant::Secondary } else { ButtonVariant::Ghost });
        view! {
            <Button
                attr:aria-pressed=move || (step.get() == index).to_string()
                size=ButtonSize::Xs
                variant=variant
                on:click=move |_| step.set(index)
            >
                {label}
            </Button>
        }
    };
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock
                code=CODE
                language="typescript"
                show_line_numbers=true
                focused_lines=Signal::derive(move || CodeBlockLineSpec::from(STEPS[step.get()].1))
            >
                <CodeBlockHeader class="gap-1.5">
                    <CodeBlockTitle>"checkout.ts"</CodeBlockTitle>
                    <div role="group" aria-label="Walkthrough step" class="ml-auto flex items-center gap-1">
                        {STEPS.into_iter().enumerate().map(button).collect_view()}
                    </div>
                    <Badge variant=BadgeVariant::PrimaryLight>{move || step.get() + 1} "/" {STEPS.len()}</Badge>
                </CodeBlockHeader>
            </CodeBlock>
        </div>
    }
}
