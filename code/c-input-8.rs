use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-tel">"Phone"</FieldLabel>
            <Input attr:id="input-demo-tel" r#type="tel" attr:placeholder="+1 (555) 123-4567" />
        </Field>
    }
}
