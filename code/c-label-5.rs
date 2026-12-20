use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel5() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-required">
                "Email address"
                <span class="text-destructive">"*"</span>
            </Label>
            <Input attr:id="label-required" r#type="email" attr:placeholder="you@example.com" attr:required="" />
        </Field>
    }
}
