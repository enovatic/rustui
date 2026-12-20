use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "Notifications")>
                    <div class="relative">
                        <Icon icon=lucide::BELL_ICON />
                        <span class="bg-destructive absolute -top-1 -right-1 block size-2 rounded-full" />
                    </div>
                </TooltipTrigger>
                <TooltipContent>
                    <div class="flex flex-col gap-1.5">
                        <p class="text-sm font-medium">"3 new notifications"</p>
                        <a href="#" class="text-xs font-medium underline underline-offset-2">"View all →"</a>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
