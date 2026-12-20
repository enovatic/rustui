use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "More information")>
                    <Icon icon=lucide::INFO_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-center text-sm">"Additional information and help context."</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
