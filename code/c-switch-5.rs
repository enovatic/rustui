use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch5() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <FieldLabel>"Notification Settings"</FieldLabel>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-email" default_checked=true />
                <FieldLabel html_for="sg-email">"Email notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-sms" />
                <FieldLabel html_for="sg-sms">"SMS notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-push" default_checked=true />
                <FieldLabel html_for="sg-push">"Push notifications"</FieldLabel>
            </Field>
        </Field>
    }
}
