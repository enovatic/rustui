use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput2() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="input-demo-email">"Email"</FieldLabel>
            <Input attr:id="input-demo-email" r#type="email" attr:placeholder="name@example.com" />
        </Field>
    }
}
