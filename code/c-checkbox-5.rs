use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox5() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto max-w-xs">
            <Checkbox id="terms-2" default_checked=true />
            <FieldContent>
                <FieldLabel html_for="terms-2">"Accept terms and conditions"</FieldLabel>
                <FieldDescription>
                    "This checkbox is used to accept the terms and conditions."
                </FieldDescription>
            </FieldContent>
        </Field>
    }
}
