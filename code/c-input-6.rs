use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput6() -> impl IntoView {
    let value = RwSignal::new("".to_string());
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="bio">"Description"</FieldLabel>
                <span class="text-muted-foreground text-xs">
                    {move || (value.get().encode_utf16().count() as i32).to_string()}
                    "/"
                    {"50"}
                </span>
            </div>
            <Input attr:id="bio" attr:maxlength="50" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:placeholder="Description of your project" />
        </Field>
    }
}
