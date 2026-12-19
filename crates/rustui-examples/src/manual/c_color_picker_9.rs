use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CColorPicker9() -> impl IntoView {
    let color = RwSignal::new(Some("#2563eb".to_string()));
    let recent = RwSignal::new(["#0f172a", "#e11d48", "#f59e0b", "#10b981"].map(String::from).to_vec());
    let keep = move |next: Option<String>| {
        let Some(next) = next else { return };
        recent.update(|list| {
            list.retain(|item| *item != next);
            list.insert(0, next);
            list.truncate(8);
        });
    };
    let presets = Signal::derive(move || recent.get().into_iter().map(ColorPickerPreset::from).collect::<Vec<_>>());
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="brush-color-label" html_for="brush-color">
                    "Brush color"
                </FieldLabel>
                // `on_value_commit` fires once per pick, when a drag is released, so dragging across the area adds one
                // recent color, not hundreds.
                <ColorPicker
                    id="brush-color"
                    value=color
                    on_value_change=move |next| color.set(next)
                    on_value_commit=keep
                    labelled_by="brush-color-label"
                    described_by="brush-color-description"
                >
                    <ColorPickerTrigger />
                    <ColorPickerContent>
                        <ColorPickerPanel>
                            <ColorPickerArea />
                            <div class="flex items-center gap-3">
                                <ColorPickerEyeDropper />
                                <ColorPickerSlider channel=ColorPickerChannel::Hue />
                            </div>
                            <ColorPickerFields />
                            <div class="flex flex-col gap-2">
                                <span id="brush-recent-label" class="text-muted-foreground text-xs font-medium">
                                    "Recent"
                                </span>
                                <ColorPickerSwatches colors=presets attr:aria-labelledby="brush-recent-label" />
                            </div>
                        </ColorPickerPanel>
                    </ColorPickerContent>
                </ColorPicker>
                <FieldDescription attr:id="brush-color-description">
                    "Colors you pick are kept under Recent."
                </FieldDescription>
            </Field>
        </div>
    }
}
