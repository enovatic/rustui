use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}
