use leptos::prelude::*;
use rustui::*;

use leptos::web_sys::{FormData, SubmitEvent};

const ID: &str = "c-color-picker-15-field";
const HINT: &str = "c-color-picker-15-hint";

#[component]
pub fn CColorPicker15() -> impl IntoView {
    let invalid = RwSignal::new(false);
    let saved = RwSignal::new(None::<String>);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        // The picker submits its value under `name`, or "" while empty.
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let color = data.get("brandColor").as_string().filter(|color| !color.is_empty());
        invalid.set(color.is_none());
        saved.set(color);
    };
    let picked = move |next: Option<String>| {
        if next.is_some() {
            invalid.set(false);
        }
    };
    let reset = move |_| {
        // The picker returns to its default (empty) on the same reset.
        invalid.set(false);
        saved.set(None);
    };
    view! {
        // `novalidate`: the Field draws the error, not the browser bubble.
        <form novalidate class="mx-auto w-full max-w-sm" on:submit=submit on:reset=reset>
            <FieldGroup>
                <Field attr:data-invalid=move || invalid.get().then_some("true")>
                    <FieldLabel html_for=ID>"Brand color"</FieldLabel>
                    <ColorPicker
                        id=ID
                        name="brandColor"
                        required=true
                        invalid=invalid
                        described_by=HINT
                        on_value_change=picked
                    >
                        <ColorPickerInput placeholder="Type or pick a color" />
                        <ColorPickerContent />
                    </ColorPicker>
                    // One id for both, so the description follows whichever shows.
                    {move || {
                        if invalid.get() {
                            view! { <FieldError attr:id=HINT>"Choose a brand color to continue."</FieldError> }
                                .into_any()
                        } else {
                            view! {
                                <FieldDescription attr:id=HINT>
                                    "Used on the login page, emails and invoices."
                                </FieldDescription>
                            }
                                .into_any()
                        }
                    }}
                </Field>
                <div class="flex items-center gap-2">
                    <Button r#type="submit">"Save"</Button>
                    <Button r#type="reset" variant=ButtonVariant::Outline>
                        "Reset"
                    </Button>
                    <p role="status" class="text-muted-foreground ms-auto min-w-0 truncate text-sm">
                        {move || saved.get().map(|color| format!("Saved {}", color.to_uppercase()))}
                    </p>
                </div>
            </FieldGroup>
        </form>
    }
}
