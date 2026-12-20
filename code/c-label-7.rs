use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CLabel7() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-tooltip" class="gap-1">
                "API Key"
                <TooltipProvider>
                    <Tooltip>
                        <TooltipTrigger class="inline-flex items-center">
                            <span class="text-muted-foreground inline-flex cursor-help">
                                <Icon icon=lucide::INFO_ICON class="size-3.5" />
                            </span>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"Your API key can be found in the developer settings."</p>
                        </TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            </Label>
            <Input attr:id="label-tooltip" attr:placeholder="sk_live_..." class="font-mono" />
        </Field>
    }
}
