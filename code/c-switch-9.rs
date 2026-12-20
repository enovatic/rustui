use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSwitch9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-tooltip" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="sw-tooltip">"Two-factor authentication"</FieldLabel>
                    <Tooltip>
                        <TooltipTrigger class="text-muted-foreground">
                            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                        </TooltipTrigger>
                        <TooltipContent side=Side::Right>
                            "Adds an extra layer of security by requiring a verification code on login."
                        </TooltipContent>
                    </Tooltip>
                </div>
            </Field>
        </div>
    }
}
