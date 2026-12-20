use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup13() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Search documentation..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Kbd>"⌘K"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
