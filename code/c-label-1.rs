use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel1() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-demo-username">"Username"</Label>
            <Input attr:id="label-demo-username" attr:placeholder="Enter your username…" />
        </Field>
    }
}
