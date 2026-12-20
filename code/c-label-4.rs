use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel4() -> impl IntoView {
    view! {
        <Field attr:data-disabled="true" class="w-full max-w-xs">
            <Label html_for="label-demo-disabled">"Disabled Field"</Label>
            <Input attr:id="label-demo-disabled" attr:placeholder="Disabled input…" disabled=true />
        </Field>
    }
}
