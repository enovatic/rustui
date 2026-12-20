use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle1() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle attr:aria-label="Toggle bold" default_pressed=true>
                <Icon icon=lucide::BOLD_ICON />
            </Toggle>
            <Toggle attr:aria-label="Toggle italic">
                <Icon icon=lucide::ITALIC_ICON />
            </Toggle>
            <Toggle attr:aria-label="Toggle underline">
                <Icon icon=lucide::UNDERLINE_ICON />
            </Toggle>
        </div>
    }
}
