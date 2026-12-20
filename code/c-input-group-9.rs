use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup9() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"$"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput r#type="number" attr:placeholder="0.00" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText>"USD"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
