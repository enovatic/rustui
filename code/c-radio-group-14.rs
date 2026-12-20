use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CRadioGroup14() -> impl IntoView {
    view! {
        <RadioGroup default_value="public" class="w-full max-w-xs">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="public" id="vis-public" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="vis-public">"Public"</FieldLabel>
                    <TooltipProvider>
                        <Tooltip>
                            <TooltipTrigger class="text-muted-foreground">
                                <span>
                                    <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                                </span>
                            </TooltipTrigger>
                            <TooltipContent side=Side::Right>
                                "Anyone on the internet can see this."
                            </TooltipContent>
                        </Tooltip>
                    </TooltipProvider>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="private" id="vis-private" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="vis-private">"Private"</FieldLabel>
                    <Tooltip>
                        <TooltipTrigger class="text-muted-foreground">
                            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                        </TooltipTrigger>
                        <TooltipContent side=Side::Right>
                            "Only you and collaborators can access this."
                        </TooltipContent>
                    </Tooltip>
                </div>
            </Field>
        </RadioGroup>
    }
}
