use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CColorPicker8() -> impl IntoView {
    let value = RwSignal::new(Some("#f43f5e".to_string()));
    view! {
        <Card class="w-fit">
            <CardContent>
                <div class="flex flex-col items-center gap-5">
                    <ColorPicker value=value on_value_change=move |next| value.set(next) label="Brush">
                        // The area fills the square inside the ring: hue on the ring, saturation and brightness in the
                        // middle.
                        <ColorPickerWheel class="size-56">
                            <ColorPickerArea class="size-full" />
                        </ColorPickerWheel>
                        <ColorPickerFields
                            formats=[ColorPickerFormat::Hex, ColorPickerFormat::Rgb, ColorPickerFormat::Hsl]
                            class="w-56"
                        />
                    </ColorPicker>
                </div>
            </CardContent>
        </Card>
    }
}
