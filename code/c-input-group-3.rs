use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup3() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <InputGroup>
                <InputGroupInput attr:placeholder="Invalid field" attr:aria-invalid="true" />
            </InputGroup>
        </Field>
    }
}
