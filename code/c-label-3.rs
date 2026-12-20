use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel3() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-demo-message">"Message"</Label>
            <Textarea attr:id="label-demo-message" attr:placeholder="Type your message here…" />
        </Field>
    }
}
