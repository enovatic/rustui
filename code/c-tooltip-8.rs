use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <TooltipProvider>
                <div class="flex items-center gap-1">
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Bold")>
                            <Icon icon=lucide::BOLD_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Bold"</TooltipContent>
                    </Tooltip>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Italic")>
                            <Icon icon=lucide::ITALIC_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Italic"</TooltipContent>
                    </Tooltip>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Underline")>
                            <Icon icon=lucide::UNDERLINE_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Underline"</TooltipContent>
                    </Tooltip>
                    <div class="flex items-center">
                        <Separator orientation=Orientation::Vertical class="mx-1 h-5 leading-none" />
                    </div>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Image")>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Insert Image"</TooltipContent>
                    </Tooltip>
                </div>
            </TooltipProvider>
        </div>
    }
}
