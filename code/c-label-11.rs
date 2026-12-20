use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel11() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs" attr:data-invalid="true">
            <Label html_for="label-error">"Email"</Label>
            <Input attr:id="label-error" r#type="email" attr:value="invalid-email" attr:aria-invalid="true" />
            <FieldError>"Please enter a valid email address"</FieldError>
        </Field>
    }
}
