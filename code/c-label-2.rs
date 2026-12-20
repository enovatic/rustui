use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel2() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="mx-auto w-auto">
            <Checkbox id="label-demo-terms" />
            <Label html_for="label-demo-terms">"Accept terms and conditions"</Label>
        </Field>
    }
}
