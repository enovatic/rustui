use leptos::prelude::*;
use rustui::*;

const PATCH: &str = "export async function retryPayment(orderId: string) {
  const order = await orders.find(orderId)
  await payments.charge(order)
  const receipt = await payments.charge(order, { idempotencyKey: orderId })
  await notify.customer(order, receipt)
  return receipt
}";

#[component]
pub fn CCodeBlock22() -> impl IntoView {
    // Vrai : accepté. Faux : refusé.
    let decision = RwSignal::new(None::<bool>);
    let status = move || match decision.get() {
        None => "Agent proposed this change",
        Some(true) => "Change applied to the branch",
        Some(false) => "Change discarded",
    };
    // Le premier bouton change de rôle au lieu d'être remplacé : il garde le focus.
    let variant =
        Signal::derive(move || if decision.get().is_none() { ButtonVariant::Outline } else { ButtonVariant::Ghost });
    let on_first = move |_| decision.update(|decision| *decision = decision.is_none().then_some(false));
    let accept = move || {
        decision.get().is_none().then(|| {
            view! {
                <Button size=ButtonSize::Sm on:click=move |_| decision.set(Some(true))>
                    "Accept"
                </Button>
            }
        })
    };
    view! {
        <Card class="w-full max-w-2xl gap-0 py-0">
            <CardContent class="p-0">
                <CodeBlock
                    code=PATCH
                    language="typescript"
                    show_line_numbers=true
                    variant=CodeBlockVariant::Ghost
                    diff=CodeBlockDiffSpec { added: "4-6".into(), removed: [3].into() }
                >
                    <CodeBlockHeader>
                        <CodeBlockTitle>"billing/retry-payment.ts"</CodeBlockTitle>
                        <div class="ml-auto flex items-center gap-1.5">
                            <Badge variant=BadgeVariant::SuccessLight>"+3"</Badge>
                            <Badge variant=BadgeVariant::DestructiveLight>"-1"</Badge>
                        </div>
                    </CodeBlockHeader>
                </CodeBlock>
            </CardContent>
            <CardFooter class="border-border bg-muted/40 border-t px-3 py-2!">
                <span class="text-muted-foreground text-xs">{status}</span>
                <div class="ml-auto flex items-center gap-1.5">
                    <Button size=ButtonSize::Sm variant=variant on:click=on_first>
                        {move || if decision.get().is_none() { "Reject" } else { "Undo" }}
                    </Button> {accept}
                </div>
            </CardFooter>
        </Card>
    }
}
