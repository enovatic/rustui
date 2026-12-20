use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox3() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto" attr:data-invalid="true">
            <Checkbox id="invalid" attr:aria-invalid="true" />
            <FieldLabel html_for="invalid">"Invalid checkbox"</FieldLabel>
        </Field>
    }
}
