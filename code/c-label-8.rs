use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel8() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-badge" class="gap-2">
                "Webhook URL"
                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
            </Label>
            <Input attr:id="label-badge" r#type="url" attr:value="https://api.example.com/webhooks" class="font-mono text-xs" />
        </Field>
    }
}
