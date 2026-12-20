use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTooltip2() -> impl IntoView {
    view! {
        <div class="grid max-w-xs grid-cols-3 gap-2">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline start"
                </TooltipTrigger>
                <TooltipContent side=Side::InlineStart>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Left"
                </TooltipTrigger>
                <TooltipContent side=Side::Left>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Top"
                </TooltipTrigger>
                <TooltipContent side=Side::Top>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Bottom"
                </TooltipTrigger>
                <TooltipContent side=Side::Bottom>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Right"
                </TooltipTrigger>
                <TooltipContent side=Side::Right>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline end"
                </TooltipTrigger>
                <TooltipContent side=Side::InlineEnd>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
