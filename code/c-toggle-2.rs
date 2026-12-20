use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle italic">
                <Icon icon=lucide::ITALIC_ICON />
                "Italic"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bold">
                <Icon icon=lucide::BOLD_ICON />
                "Bold"
            </Toggle>
        </div>
    }
}
