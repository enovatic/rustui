use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput17() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center gap-2">
                <FieldLabel html_for="api-key">"API Key"</FieldLabel>
                <Badge variant=BadgeVariant::SuccessLight>"New"</Badge>
            </div>
            <Input attr:id="api-key" attr:placeholder="9f82a1c4b7e243d8a6c9f1e2a3b4c5d6" />
        </Field>
    }
}
