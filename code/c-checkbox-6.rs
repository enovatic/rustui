use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox6() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-1" default_checked=true class="data-checked:border-blue-500 data-checked:bg-blue-500 dark:data-checked:border-blue-500 dark:data-checked:bg-blue-500" />
                <FieldLabel html_for="color-1">"Blue checkbox"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-2" default_checked=true class="data-checked:border-green-500 data-checked:bg-green-500 dark:data-checked:border-green-500 dark:data-checked:bg-green-500" />
                <FieldLabel html_for="color-2">"Green checkbox"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-3" default_checked=true class="data-checked:border-yellow-500 data-checked:bg-yellow-500 dark:data-checked:border-yellow-500 dark:data-checked:bg-yellow-500" />
                <FieldLabel html_for="color-3">"Yellow checkbox"</FieldLabel>
            </Field>
        </div>
    }
}
