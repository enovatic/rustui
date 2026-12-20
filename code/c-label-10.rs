use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel10() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex flex-col gap-1">
                <Label html_for="label-helper">"API Key"</Label>
                <FieldDescription>"Your secret key for API authentication"</FieldDescription>
            </div>
            <Input attr:id="label-helper" attr:placeholder="sk_live_..." class="font-mono" />
        </Field>
    }
}
