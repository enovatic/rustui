use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger class="text-muted-foreground hover:text-foreground cursor-pointer transition-colors">
                    <div class="flex items-center gap-1.5 text-sm">
                        <Icon icon=lucide::TAG_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                        "3 labels"
                    </div>
                </TooltipTrigger>
                <TooltipContent class="p-3">
                    <div class="flex flex-col gap-2">
                        <span class="font-medium">"Labels"</span>
                        <div class="flex items-center gap-1.5">
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs>"Bug"</Badge>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Xs>"Frontend"</Badge>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Xs>"High Priority"</Badge>
                        </div>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
