use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput12() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-file">"File"</FieldLabel>
            <Input attr:id="input-demo-file" r#type="file" />
        </Field>
    }
}
