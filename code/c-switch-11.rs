use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch11() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-blue" default_checked=true class="data-checked:bg-blue-500" />
                <FieldLabel html_for="sw-blue">"Blue"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-green" default_checked=true class="data-checked:bg-green-500" />
                <FieldLabel html_for="sw-green">"Green"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-yellow" default_checked=true class="data-checked:bg-yellow-500" />
                <FieldLabel html_for="sw-yellow">"Yellow"</FieldLabel>
            </Field>
        </div>
    }
}
