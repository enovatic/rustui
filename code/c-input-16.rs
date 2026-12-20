use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInput16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center gap-2">
                <FieldLabel html_for="username">"Username"</FieldLabel>
                <Tooltip>
                    <TooltipTrigger class="inline-flex items-center">
                        <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent>"Your unique identifier on the platform."</TooltipContent>
                </Tooltip>
            </div>
            <Input attr:id="username" attr:placeholder="johndoe" />
            <FieldDescription>"Your unique identifier on the platform."</FieldDescription>
        </Field>
    }
}
