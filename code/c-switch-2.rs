use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <FieldLabel html_for="switch-with-desc" class="w-full max-w-xs">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Share across devices"</FieldTitle>
                        <FieldDescription>
                            "Focus is shared across devices, and turns off when you leave the app."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="switch-with-desc" />
                </Field>
            </FieldLabel>
        </div>
    }
}
