use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput13() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="company">
                "Company "
                <span class="text-destructive">"*"</span>
            </FieldLabel>
            <Input attr:id="company" attr:placeholder="Wotso Inc." />
        </Field>
    }
}
