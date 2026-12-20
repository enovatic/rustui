use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput18() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between gap-2">
                <FieldLabel html_for="middle-name">"Middle Name"</FieldLabel>
                <Badge variant=BadgeVariant::WarningOutline size=BadgeSize::Sm>"Optional"</Badge>
            </div>
            <Input attr:id="middle-name" attr:placeholder="Alexander" />
        </Field>
    }
}
