use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Input attr:id="basic-input" r#type="text" attr:placeholder="Basic Input" />
        </Field>
    }
}
