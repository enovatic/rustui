use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox4() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="indeterminate" indeterminate=true />
            <FieldLabel html_for="indeterminate">"Indeterminate state"</FieldLabel>
        </Field>
    }
}
