use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggle5() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Disabled toggle" disabled=true>"Disabled"</Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Disabled outline toggle" disabled=true>
                "Disabled"
            </Toggle>
        </div>
    }
}
