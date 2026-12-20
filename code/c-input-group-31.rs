use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup31() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon class="pr-0 pl-3">
                    <InputGroupText class="text-muted-foreground">"€"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="0.00" class="border-border border-r" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="pl-2">
                    <InputGroupText>"EUR"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
