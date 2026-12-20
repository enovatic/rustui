use js_sys::{Date, JSON};
use leptos::html::P;
use leptos::prelude::*;
use rustui::*;

const AGREE: &str = "c-signature-pad-7-agree";

fn today() -> String {
    let options = JSON::parse(r#"{ "dateStyle": "medium" }"#).unwrap_or_default();
    Date::new_0().to_locale_string("en-US", &options).into()
}

#[component]
pub fn CSignaturePad7() -> impl IntoView {
    let strokes = RwSignal::new(Vec::<SignaturePadStroke>::new());
    let agreed = RwSignal::new(false);
    let signed_at = RwSignal::new(None::<String>);
    let signed = Memo::new(move |_| signed_at.read().is_some());
    let pad = SignaturePadApi::new();

    let start_over = move |_| {
        signed_at.set(None);
        strokes.set(Vec::new());
        agreed.set(false);
        request_animation_frame(move || pad.focus());
    };
    let done = NodeRef::<P>::new();
    Effect::new(move |_| {
        if let Some(done) = done.get() {
            let _ = done.focus();
        }
    });

    view! {
        <Card class="mx-auto w-full max-w-md">
            <CardHeader>
                <CardTitle>"Service agreement"</CardTitle>
                <CardDescription>"Northwind Studio, 12-month retainer"</CardDescription>
                <CardAction>
                    // Up here, away from Sign agreement, so a double click on it
                    // cannot land on Start over and wipe what was just signed.
                    <div class="flex items-center gap-2">
                        <Show when=move || signed.get()>
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Xs on:click=start_over>
                                "Start over"
                            </Button>
                        </Show>
                        <Badge variant=Signal::derive(move || {
                            if signed.get() { BadgeVariant::SuccessLight } else { BadgeVariant::WarningLight }
                        })>{move || if signed.get() { "Signed" } else { "Awaiting signature" }}</Badge>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-4">
                    <p class="text-muted-foreground text-sm">
                        "By signing you accept the scope, the payment schedule and the 30-day notice period in sections 2 to 5."
                    </p>
                    <SignaturePad
                        api=pad
                        value=strokes
                        on_value_change=move |next| strokes.set(next)
                        read_only=signed
                    >
                        <SignaturePadArea label="Client signature" class="h-36">
                            <SignaturePadGuide />
                            <SignaturePadPlaceholder />
                            <Show when=move || !signed.get()>
                                <SignaturePadControls position=SignaturePadControlsPosition::TopEnd>
                                    <SignaturePadClear variant=ButtonVariant::Ghost />
                                </SignaturePadControls>
                            </Show>
                        </SignaturePadArea>
                        <div class="text-muted-foreground flex justify-between text-xs">
                            <span>"Maya Chen, Client"</span>
                            <span>{move || signed_at.get().unwrap_or_else(|| "Dated on signing".to_string())}</span>
                        </div>
                    </SignaturePad>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox
                            id=AGREE
                            checked=agreed
                            disabled=signed
                            on_checked_change=move |checked| agreed.set(checked)
                        />
                        <FieldLabel html_for=AGREE>"I have read and agree to the agreement"</FieldLabel>
                    </Field>
                </div>
            </CardContent>
            <CardFooter>
                {move || {
                    if signed.get() {
                        view! {
                            <p
                                node_ref=done
                                tabindex="-1"
                                role="status"
                                class="w-full text-center text-sm font-medium outline-none"
                            >
                                "Agreement signed"
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Button
                                class="w-full"
                                disabled=Signal::derive(move || !agreed.get() || strokes.read().is_empty())
                                on:click=move |_| signed_at.set(Some(today()))
                            >
                                "Sign agreement"
                            </Button>
                        }
                            .into_any()
                    }
                }}
            </CardFooter>
        </Card>
    }
}
