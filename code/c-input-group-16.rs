use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup16() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup class="h-auto">
                <InputGroupInput attr:placeholder="First name" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockStart>
                    <InputGroupText class="font-medium">"User Profile"</InputGroupText>
                    <Icon icon=lucide::INFO_ICON class="ml-auto" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
