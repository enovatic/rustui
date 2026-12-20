use leptos::prelude::*;
use rustui::*;

const CODE: &str = "export function parseAmount(input: string) {
  const value = parseInt(input)
  if (value == NaN) return 0
  return value
}";

#[component]
pub fn CCodeBlock11() -> impl IntoView {
    let levels = CodeBlockLevelSpec { error: [3].into(), warning: [2].into(), ..Default::default() };
    view! {
        <div class="w-full max-w-2xl">
            <CodeBlock code=CODE language="typescript" show_line_numbers=true line_levels=levels>
                <CodeBlockHeader>
                    <CodeBlockTitle>"parse-amount.ts"</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        <Badge variant=BadgeVariant::DestructiveLight>"1 error"</Badge>
                        <Badge variant=BadgeVariant::WarningLight>"1 warning"</Badge>
                    </div>
                </CodeBlockHeader>
                // Un seul groupe pour tout le bloc, affiché dans la ligne active si elle a un problème.
                <CodeBlockLineActions let:active>
                    {active
                        .state
                        .level
                        .map(|_| {
                            view! {
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background">
                                    "Fix line "
                                    {active.line}
                                </Button>
                            }
                        })}
                </CodeBlockLineActions>
            </CodeBlock>
        </div>
    }
}
