use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox8() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <FieldLabel>"Notification Settings"</FieldLabel>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-1" default_checked=true />
                <FieldLabel html_for="group-1">"Email notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-2" />
                <FieldLabel html_for="group-2">"SMS notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-3" default_checked=true />
                <FieldLabel html_for="group-3">"Push notifications"</FieldLabel>
            </Field>
        </Field>
    }
}
