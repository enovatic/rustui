use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput9() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-url">"URL"</FieldLabel>
            <Input attr:id="input-demo-url" r#type="url" attr:placeholder="https://example.com" />
        </Field>
    }
}
