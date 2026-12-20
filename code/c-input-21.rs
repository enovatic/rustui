use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInput21() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="security-code">"Security Code"</FieldLabel>
            <Input attr:id="security-code" attr:placeholder="Enter your security code" attr:aria-invalid="true" />
            <FieldError class="mt-2 space-y-1.5 text-xs">
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code must be at least 12 characters long"</span>
                </div>
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code must contain at least one uppercase letter"</span>
                </div>
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code cannot include common words or patterns"</span>
                </div>
            </FieldError>
        </Field>
    }
}
