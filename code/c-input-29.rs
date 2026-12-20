use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput29() -> impl IntoView {
    let value = RwSignal::new("50".to_string());
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="range-slider">"Volume"</FieldLabel>
                <span class="text-muted-foreground text-xs font-medium">{move || value.get()}</span>
            </div>
            <Input
                attr:id="range-slider"
                attr:r#type="range"
                attr:min="0"
                attr:max="100"
                prop:value=move || value.get()
                attr:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
                class="bg-muted accent-primary h-2 cursor-pointer appearance-none"
            />
        </Field>
    }
}
