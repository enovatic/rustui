use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup30() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon class="pr-2">
                    <InputGroupText>"€"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="0.00" class="border-border border-x" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="pl-2">
                    <InputGroupText>"EUR"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
