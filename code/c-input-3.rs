use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput3() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-username">"Username"</FieldLabel>
            <Input attr:id="input-demo-username" r#type="text" attr:placeholder="Enter your username" />
            <FieldDescription>"Choose a unique username for your account."</FieldDescription>
        </Field>
    }
}
