use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup15() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <InputGroup>
                <InputGroupInput attr:value="shadcn_ui" disabled=true />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
