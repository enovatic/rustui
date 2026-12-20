use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="switch-basic" />
                <FieldLabel html_for="switch-basic">"Airplane Mode"</FieldLabel>
            </Field>
        </div>
    }
}
