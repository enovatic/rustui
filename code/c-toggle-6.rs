use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bookmark">
                <Icon icon=lucide::BOOKMARK_ICON class="group-aria-pressed/toggle:fill-accent-foreground" />
                "Bookmark"
            </Toggle>
        </div>
    }
}
