use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput28() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="color-picker">"Theme Color"</FieldLabel>
            <Input attr:id="color-picker" r#type="color" class="h-10 w-20 cursor-pointer p-1" attr:value="#3b82f6" />
        </Field>
    }
}
