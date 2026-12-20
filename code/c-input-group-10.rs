use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup10() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Query..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton>"Search"</InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
