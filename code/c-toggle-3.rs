use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggle3() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Small toggle">
                "Small"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Default attr:aria-label="Default toggle">
                "Default"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline size=ToggleSize::Lg attr:aria-label="Large toggle">
                "Large"
            </Toggle>
        </div>
    }
}
