use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}
