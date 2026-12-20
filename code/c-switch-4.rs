use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch4() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start justify-start gap-3">
            <div class="flex items-center gap-2">
                <Switch id="switch-sm" size=SwitchSize::Sm />
                <Label html_for="switch-sm">"Small Switch"</Label>
            </div>
            <div class="flex items-center gap-2">
                <Switch id="switch-default" size=SwitchSize::Default />
                <Label html_for="switch-default">"Default Switch"</Label>
            </div>
        </div>
    }
}
