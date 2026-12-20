use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTooltip6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "System Status"
                </TooltipTrigger>
                <TooltipContent class="p-2">
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"API"</span>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Operational"</Badge>
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"Database"</span>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Operational"</Badge>
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"CDN"</span>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Degraded"</Badge>
                        </div>
                        <p class="text-[10px] opacity-80">"Updated 2 min ago"</p>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
