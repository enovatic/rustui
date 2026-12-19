use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CColorPicker2() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="accent-color-label" html_for="accent-color">
                    "Accent color"
                </FieldLabel>
                // With no children the picker renders its own trigger and popover. `labelled_by` keeps the value in the
                // trigger's name, so it reads "Accent color #0EA5E9" rather than the label alone.
                <ColorPicker
                    id="accent-color"
                    default_value="#0ea5e9"
                    labelled_by="accent-color-label"
                    described_by="accent-color-description"
                />
                <FieldDescription attr:id="accent-color-description">
                    "Used for links, focus rings and primary buttons."
                </FieldDescription>
            </Field>
        </div>
    }
}
