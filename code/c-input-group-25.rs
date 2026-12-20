use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup25() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON class="text-muted-foreground size-4" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Search logs..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupText class="text-muted-foreground text-xs">"12 results"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
