use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-error">"Email"</FieldLabel>
            <Input attr:id="input-demo-error" r#type="email" attr:placeholder="name@example.com" attr:aria-invalid="true" />
            <FieldError>"Please enter a valid email address."</FieldError>
        </Field>
    }
}
