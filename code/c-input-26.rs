use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput26() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="subtle-bg">"Subtle Background"</FieldLabel>
            <Input attr:id="subtle-bg" class="bg-muted focus-visible:bg-muted hover:bg-muted transition-colors duration-300" attr:placeholder="Enter text..." />
        </Field>
    }
}
