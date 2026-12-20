use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox2() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal attr:data-disabled="true" class="w-auto">
            <Checkbox id="disabled-2" disabled=true default_checked=true />
            <FieldLabel html_for="disabled-2">"Disabled checkbox"</FieldLabel>
        </Field>
    }
}
