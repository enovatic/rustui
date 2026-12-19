// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/textarea (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Textarea attr:placeholder="Type your message here…" class="w-full" />
        </div>
    }
}

#[component]
pub fn CTextarea2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Textarea attr:placeholder="Type your message here…" attr:aria-invalid="true" class="w-full" />
        </div>
    }
}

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
