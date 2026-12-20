use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput31() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="minimal-input">"Invisible Input"</FieldLabel>
            <Input attr:id="minimal-input" attr:placeholder="Type here..." class="border-none bg-transparent p-0 shadow-none focus-visible:ring-0" />
        </Field>
    }
}
