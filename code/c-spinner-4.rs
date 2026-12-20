use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner4() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="search-loading">"Searching"</FieldLabel>
            <InputGroup attr:id="search-loading">
                <InputGroupInput attr:placeholder="Search records…" />
                <InputGroupAddon>
                    <Spinner class="size-4" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
