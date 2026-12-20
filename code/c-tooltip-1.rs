use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTooltip1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Show Tooltip"
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
