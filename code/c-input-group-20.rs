use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup20() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="search-input">"Search Components"</FieldLabel>
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON class="text-muted-foreground" />
                </InputGroupAddon>
                <InputGroupInput attr:id="search-input" attr:placeholder="Search..." />
            </InputGroup>
        </Field>
    }
}
