use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput r#type="email" attr:placeholder="you@example.com" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::MAIL_ICON />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
