use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=toggle_as(ToggleVariant::Outline, ToggleSize::Default).attr("aria-label", "Pin to sidebar")>
                    <Icon icon=lucide::PIN_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"Pin to sidebar"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
