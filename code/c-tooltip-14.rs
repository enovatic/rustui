use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground hover:text-foreground cursor-pointer transition-colors">
                        <div class="flex items-center gap-1">
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <span class="text-sm">"report-q4.pdf"</span>
                        </div>
                    </TooltipTrigger>
                    <TooltipContent class="p-3">
                        <div class="flex flex-col gap-2">
                            <div class="flex items-center gap-2">
                                <div class="bg-muted rounded-md flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col gap-0.5">
                                    <span class="font-medium">"report-q4.pdf"</span>
                                    <span class="opacity-80">"2.4 MB · Uploaded 3 days ago"</span>
                                </div>
                            </div>
                            <div class="flex items-center gap-1.5">
                                <Badge variant=BadgeVariant::Info size=BadgeSize::Xs>"PDF"</Badge>
                                <Badge variant=BadgeVariant::Success size=BadgeSize::Xs>"Verified"</Badge>
                            </div>
                        </div>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        </div>
    }
}
