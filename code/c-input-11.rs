use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput11() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-date">"Date"</FieldLabel>
            <Input attr:id="input-demo-date" r#type="date" />
        </Field>
    }
}
