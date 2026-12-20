use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput10() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-number">"Number"</FieldLabel>
            <Input attr:id="input-demo-number" r#type="number" attr:placeholder="123" />
        </Field>
    }
}
