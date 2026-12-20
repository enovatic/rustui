use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel6() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-optional">
                "Phone number"
                <span class="text-muted-foreground">"(optional)"</span>
            </Label>
            <Input attr:id="label-optional" r#type="tel" attr:placeholder="+1 (555) 000-0000" />
        </Field>
    }
}
