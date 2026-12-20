use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm).attr("aria-label", "Save")>
                    <Icon icon=lucide::SAVE_ICON />
                </TooltipTrigger>
                <TooltipContent class="pr-1.5">
                    <div class="flex items-center gap-2 text-sm">
                        "Save Changes "
                        <Kbd>"S"</Kbd>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
