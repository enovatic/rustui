use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CColorPicker3() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel html_for="canvas-background">"Canvas background"</FieldLabel>
                // The input reads any CSS color on blur or Enter and writes it back as hex; the swatch button opens the
                // full picker.
                <ColorPicker id="canvas-background" default_value="#f8fafc">
                    <ColorPickerInput described_by="canvas-background-description" />
                    <ColorPickerContent />
                </ColorPicker>
                <FieldDescription attr:id="canvas-background-description">
                    "Type a hex code, rgb(), hsl(), oklch() or a name like tomato."
                </FieldDescription>
            </Field>
        </div>
    }
}
