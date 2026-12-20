use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea5() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Field class="w-full">
                <FieldLabel html_for="textarea-disabled">"Message (Disabled)"</FieldLabel>
                <Textarea attr:id="textarea-disabled" attr:placeholder="Type your message here…" attr:disabled="" />
            </Field>
        </div>
    }
}
