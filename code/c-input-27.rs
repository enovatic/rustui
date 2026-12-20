use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput27() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="bottom-border">"Bottom Border Only"</FieldLabel>
            <Input attr:id="bottom-border" class="focus-visible:border-primary rounded-none border-x-0 border-t-0 border-b-2 px-0 shadow-none focus-visible:ring-0" attr:placeholder="Type here..." />
        </Field>
    }
}
