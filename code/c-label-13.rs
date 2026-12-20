use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel13() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-status" class="gap-1.5">
                "Server Status"
                <span class="relative flex size-2">
                    <span class="absolute inline-flex size-full animate-ping rounded-full bg-green-400 opacity-75" />
                    <span class="relative inline-flex size-2 rounded-full bg-green-500" />
                </span>
            </Label>
            <Input attr:id="label-status" attr:value="Online" disabled=true />
        </Field>
    }
}
