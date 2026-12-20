use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch3() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start justify-start gap-3">
            <div class="flex items-center gap-2">
                <Switch id="switch-disabled-unchecked" disabled=true />
                <Label html_for="switch-disabled-unchecked">"Disabled (Unchecked)"</Label>
            </div>
            <div class="flex items-center gap-2">
                <Switch id="switch-disabled-checked" default_checked=true disabled=true />
                <Label html_for="switch-disabled-checked">"Disabled (Checked)"</Label>
            </div>
        </div>
    }
}
