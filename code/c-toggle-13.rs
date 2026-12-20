use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle13() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Enabled default">
                <Icon icon=lucide::BOLD_ICON />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Enabled outline">
                <Icon icon=lucide::ITALIC_ICON />
            </Toggle>
            <Toggle disabled=true attr:aria-label="Disabled default">
                <Icon icon=lucide::UNDERLINE_ICON />
            </Toggle>
            <Toggle variant=ToggleVariant::Outline disabled=true attr:aria-label="Disabled outline">
                <Icon icon=lucide::STRIKETHROUGH_ICON />
            </Toggle>
        </div>
    }
}
