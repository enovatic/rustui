use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Warning")>
                    <Icon icon=lucide::ALERT_TRIANGLE_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <div class="flex items-center gap-2 text-sm">
                        <Icon icon=lucide::ALERT_TRIANGLE_ICON class="size-4 shrink-0" />
                        "This action cannot be undone"
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
