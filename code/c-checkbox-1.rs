use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox1() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="terms" />
            <FieldLabel html_for="terms">"Basic checkbox"</FieldLabel>
        </Field>
    }
}
