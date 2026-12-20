use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Pro feature")>
                    <Icon icon=lucide::LOCK_ICON />
                </TooltipTrigger>
                <TooltipContent class="max-w-64 p-3">
                    <div class="flex flex-col gap-1.5">
                        <div class="flex items-center gap-2">
                            <span class="text-sm font-semibold">"Advanced Analytics"</span>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Pro"</Badge>
                        </div>
                        <p class="text-xs opacity-80">
                            "Unlock detailed insights, custom reports, and real-time dashboards."
                        </p>
                        <Button size=ButtonSize::Sm class="border-border/40 border">
                            "Upgrade to Pro"
                            <Icon icon=lucide::ARROW_RIGHT_ICON />
                        </Button>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
