use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput14() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-time">"Time"</FieldLabel>
            <Input attr:id="input-demo-time" r#type="time" />
        </Field>
    }
}
