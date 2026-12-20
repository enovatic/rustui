use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput25() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="custom-focus">"Custom Focus"</FieldLabel>
            <Input attr:id="custom-focus" class="focus-visible:border-emerald-500 focus-visible:ring-emerald-500/50" attr:placeholder="Green focus ring" />
        </Field>
    }
}
