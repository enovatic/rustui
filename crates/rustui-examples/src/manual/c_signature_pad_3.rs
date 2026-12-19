use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

const NAME: &str = "c-signature-pad-3-name";
const LABEL: &str = "c-signature-pad-3-label";
const HINT: &str = "c-signature-pad-3-hint";

#[component]
pub fn CSignaturePad3() -> impl IntoView {
    let invalid = RwSignal::new(false);
    let submitted = RwSignal::new(None::<(String, usize)>);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let field = |name: &str| data.get(name).as_string().unwrap_or_default();
        // The pad writes an SVG data URL into the form under its `name`.
        let signature = field("signature");
        invalid.set(signature.is_empty());
        let name = match field("name").trim() {
            "" => "Unnamed signer".to_string(),
            name => name.to_string(),
        };
        submitted.set((!signature.is_empty()).then_some((name, signature.len())));
    };
    let reset = move |_| {
        invalid.set(false);
        submitted.set(None);
    };
    view! {
        <form novalidate class="mx-auto w-full max-w-md" on:submit=submit on:reset=reset>
            <FieldGroup>
                <Field>
                    <FieldLabel html_for=NAME>"Full name"</FieldLabel>
                    <Input attr:id=NAME attr:name="name" attr:autocomplete="name" attr:placeholder="Maya Chen" />
                </Field>
                <Field attr:data-invalid=move || invalid.get().then_some("true")>
                    <FieldLabel attr:id=LABEL>"Signature"</FieldLabel>
                    <SignaturePad
                        name="signature"
                        format=SignaturePadFormat::Svg
                        required=true
                        on_stroke_start=move |_| invalid.set(false)
                    >
                        <SignaturePadArea labelled_by=LABEL described_by=HINT invalid=invalid>
                            <SignaturePadGuide />
                        </SignaturePadArea>
                    </SignaturePad>
                    {move || {
                        if invalid.get() {
                            view! { <FieldError attr:id=HINT>"Sign above to continue."</FieldError> }.into_any()
                        } else {
                            view! {
                                <FieldDescription attr:id=HINT>"Use a mouse, a finger or a stylus."</FieldDescription>
                            }
                                .into_any()
                        }
                    }}
                </Field>
                <div class="flex items-center gap-2">
                    <Button r#type="submit">"Submit"</Button>
                    <Button r#type="reset" variant=ButtonVariant::Outline>
                        "Reset"
                    </Button>
                    <p role="status" class="text-muted-foreground ms-auto min-w-0 truncate text-sm">
                        {move || {
                            submitted
                                .get()
                                .map(|(name, size)| format!("Signed by {name}, {:.1} KB SVG", size as f64 / 1024.0))
                        }}
                    </p>
                </div>
            </FieldGroup>
        </form>
    }
}
