use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-password">"Password"</FieldLabel>
            <Input attr:id="input-demo-password" r#type="password" attr:placeholder="Password" />
        </Field>
    }
}
