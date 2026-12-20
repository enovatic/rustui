use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch6() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"Push notifications"</FieldTitle>
                        <Switch default_checked=true />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"Email notifications"</FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"SMS notifications"</FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}
