use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <p class="text-sm">
                "Verified domain"
                {" "}
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground align-middle">
                        <Icon icon=lucide::BADGE_CHECK_ICON decorative=false class="size-4 text-emerald-600" attr:aria-hidden="true" />
                    </TooltipTrigger>
                    <TooltipContent>
                        <div class="flex items-center gap-2">
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Verified"</Badge>
                            <p>"Domain ownership has been confirmed."</p>
                        </div>
                    </TooltipContent>
                </Tooltip>
            </p>
        </div>
    }
}
