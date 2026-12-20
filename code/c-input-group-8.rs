use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="username" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText>"@gmail.com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
