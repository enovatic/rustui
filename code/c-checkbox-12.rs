use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCheckbox12() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::LAPTOP_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Push notifications"
                        </FieldTitle>
                        <Checkbox default_checked=true />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Email notifications"
                        </FieldTitle>
                        <Checkbox />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::SMARTPHONE_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "SMS notifications"
                        </FieldTitle>
                        <Checkbox />
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}
