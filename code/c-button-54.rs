use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton54() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Search")>
                <Icon icon=lucide::SEARCH_ICON />
            </TooltipTrigger>
            <TooltipContent class="flex items-center gap-3">
                "Search"
                <Kbd class="-mr-1">"⌘K"</Kbd>
            </TooltipContent>
        </Tooltip>
    }
}
