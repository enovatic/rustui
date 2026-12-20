use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox11() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox default_checked=true />
                        <FieldTitle>"Push notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox />
                        <FieldTitle>"Email notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox />
                        <FieldTitle>"SMS notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}
