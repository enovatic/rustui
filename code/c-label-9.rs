use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CLabel9() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-counter" class="justify-between">
                "Bio"
                <span class="text-muted-foreground">
                    {move || length.get().to_string()}
                    "/200"
                </span>
            </Label>
            <Textarea attr:id="label-counter" attr:placeholder="Tell us about yourself…" attr:maxlength="200" on:input=move |ev| length.set(event_target_value(&ev).encode_utf16().count() as i32) />
        </Field>
    }
}
