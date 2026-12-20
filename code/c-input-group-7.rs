use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="example.com" />
            </InputGroup>
        </Field>
    }
}
