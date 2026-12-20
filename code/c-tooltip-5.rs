use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Notifications")>
                    <div class="relative">
                        <Icon icon=lucide::INFO_ICON />
                        <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-3.5 -right-3.5">
                            "3"
                        </Badge>
                    </div>
                </TooltipTrigger>
                <TooltipContent class="p-3">
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-2">
                            <span class="font-medium">"Notifications"</span>
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs>"3 new"</Badge>
                        </div>
                        <div class="flex flex-col gap-1 opacity-80">
                            <p>"• Sarah commented on your PR"</p>
                            <p>"• Build #421 completed"</p>
                            <p>"• New team member joined"</p>
                        </div>
                        <a href="#" class="flex items-center gap-1 font-medium underline underline-offset-2">
                            "View all"
                            <Icon icon=lucide::ARROW_RIGHT_ICON class="size-3.5" />
                        </a>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
