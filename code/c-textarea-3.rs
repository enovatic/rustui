use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Field class="w-full">
                <FieldLabel html_for="textarea-with-label">"Your Message"</FieldLabel>
                <Textarea attr:id="textarea-with-label" attr:placeholder="Type your message here…" attr:rows="6" />
            </Field>
        </div>
    }
}
