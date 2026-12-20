use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox13() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs flex-row gap-4">
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=true class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Billings"</FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal class="justify-center">
                    <Checkbox class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Payments"</FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal class="justify-center">
                    <Checkbox class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Invoices"</FieldTitle>
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
