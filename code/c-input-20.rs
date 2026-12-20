use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput20() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-full max-w-xs">
            <FieldLabel html_for="horizontal-name" class="w-24">"Name"</FieldLabel>
            <Input attr:id="horizontal-name" attr:placeholder="John Doe" />
        </Field>
    }
}
