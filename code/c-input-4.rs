use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-disabled">"Email"</FieldLabel>
            <Input attr:id="input-demo-disabled" r#type="email" attr:placeholder="Email" disabled=true />
        </Field>
    }
}
