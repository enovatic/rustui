use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup6() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::MIC_ICON />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Listening..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::RADIO_ICON class="text-destructive animate-pulse" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
