use leptos::html::P;
use leptos::prelude::*;
use rustui::*;

const RECIPIENT: &str = "c-signature-pad-11-recipient";
const SIGNATURE: &str = "c-signature-pad-11-signature";

#[component]
pub fn CSignaturePad11() -> impl IntoView {
    let recipient = RwSignal::new(String::new());
    let strokes = RwSignal::new(Vec::<SignaturePadStroke>::new());
    let confirmed = RwSignal::new(false);

    let done = NodeRef::<P>::new();
    Effect::new(move |_| {
        if let Some(done) = done.get() {
            let _ = done.focus();
        }
    });

    view! {
        <Card class="mx-auto w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Proof of delivery"</CardTitle>
                <CardDescription>
                    <span class="flex items-center gap-2">
                        "Order #48213"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "3 parcels"
                    </span>
                </CardDescription>
                <Show when=move || confirmed.get()>
                    <CardAction>
                        <Badge variant=BadgeVariant::SuccessLight>"Delivered"</Badge>
                    </CardAction>
                </Show>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-4">
                    <Field>
                        <FieldLabel html_for=RECIPIENT>"Received by"</FieldLabel>
                        <Input
                            attr:id=RECIPIENT
                            attr:value=recipient.get_untracked()
                            prop:value=recipient
                            disabled=confirmed
                            on:input=move |ev| recipient.set(event_target_value(&ev))
                            attr:placeholder="Recipient name"
                            attr:autocomplete="off"
                        />
                    </Field>
                    <Field>
                        <FieldLabel attr:id=SIGNATURE>"Recipient signature"</FieldLabel>
                        // The area blocks page scroll under a finger, so the recipient can sign on a phone.
                        <SignaturePad
                            value=strokes
                            on_value_change=move |next| strokes.set(next)
                            read_only=confirmed
                        >
                            <SignaturePadArea labelled_by=SIGNATURE class="h-44">
                                <SignaturePadGuide />
                                <SignaturePadPlaceholder>"Hand the device to the recipient"</SignaturePadPlaceholder>
                                <Show when=move || !confirmed.get()>
                                    <SignaturePadControls position=SignaturePadControlsPosition::TopEnd>
                                        <SignaturePadUndo variant=ButtonVariant::Ghost />
                                        <SignaturePadClear variant=ButtonVariant::Ghost />
                                    </SignaturePadControls>
                                </Show>
                            </SignaturePadArea>
                        </SignaturePad>
                    </Field>
                </div>
            </CardContent>
            <CardFooter>
                {move || {
                    if confirmed.get() {
                        view! {
                            <p
                                node_ref=done
                                tabindex="-1"
                                role="status"
                                class="w-full text-center text-sm font-medium outline-none"
                            >
                                "Delivered to " {move || recipient.read().trim().to_string()}
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Button
                                size=ButtonSize::Lg
                                class="w-full"
                                disabled=Signal::derive(move || {
                                    recipient.read().trim().is_empty() || strokes.read().is_empty()
                                })
                                on:click=move |_| confirmed.set(true)
                            >
                                "Confirm delivery"
                            </Button>
                        }
                            .into_any()
                    }
                }}
            </CardFooter>
        </Card>
    }
}
