use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup2() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <InputGroup>
                <InputGroupInput attr:placeholder="Disabled field" disabled=true />
            </InputGroup>
        </Field>
    }
}
