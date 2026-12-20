use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCheckbox18() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="tooltip-checkbox" />
            <div class="flex items-center gap-1.5">
                <FieldLabel html_for="tooltip-checkbox">"Enable advanced analytics"</FieldLabel>
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground">
                        <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent side=Side::Right>
                        "Advanced analytics provides deeper insights into user behavior and system performance."
                    </TooltipContent>
                </Tooltip>
            </div>
        </Field>
    }
}
