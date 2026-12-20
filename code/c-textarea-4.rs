use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Field class="w-full">
                <FieldLabel html_for="textarea-with-desc">"Feedback"</FieldLabel>
                <Textarea attr:id="textarea-with-desc" attr:placeholder="Type your message here…" attr:rows="6" />
                <FieldDescription>"Type your message and press enter to send."</FieldDescription>
            </Field>
        </div>
    }
}
