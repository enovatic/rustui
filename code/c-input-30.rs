use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput30() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="pill-input">"Search"</FieldLabel>
            <Input attr:id="pill-input" class="rounded-full px-4" attr:placeholder="Search everything..." />
        </Field>
    }
}
