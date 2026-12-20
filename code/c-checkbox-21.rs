use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox21() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-6">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-1" default_checked=true />
                <FieldLabel html_for="inline-1" class="cursor-pointer">"Read"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-2" />
                <FieldLabel html_for="inline-2" class="cursor-pointer">"Write"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-4" default_checked=true />
                <FieldLabel html_for="inline-4" class="cursor-pointer">"Delete"</FieldLabel>
            </Field>
        </div>
    }
}
