use leptos::prelude::*;
use rustui::*;

const PROPERTIES: [(&str, &str, &str); 3] = [
    ("inspector-fill", "Fill", "#6366f1"),
    ("inspector-stroke", "Stroke", "#0f172a"),
    ("inspector-shadow", "Shadow", "#0f172a40"),
];

/// Hex and opacity apart, the way design tools print a color.
#[component]
fn InspectorValue() -> impl IntoView {
    let picker = use_color_picker();
    let hex = |color: ColorPickerColor| {
        format_color(&color.with_alpha(1.0), ColorPickerFormat::Hex).trim_start_matches('#').to_uppercase()
    };
    move || {
        picker.color().map(|color| {
            view! {
                <ColorPickerSwatch />
                <span class="font-mono text-xs">{hex(color)}</span>
                <span class="text-muted-foreground ms-auto text-xs tabular-nums">
                    {(color.alpha * 100.0).round().to_string()} "%"
                </span>
            }
        })
    }
}

#[component]
pub fn CColorPicker12() -> impl IntoView {
    let row = |(id, label, value): (&'static str, &'static str, &'static str)| {
        view! {
            <div class="grid grid-cols-[3.5rem_1fr] items-center gap-3">
                <span id=id class="text-muted-foreground text-sm">
                    {label}
                </span>
                <ColorPicker default_value=value alpha=true labelled_by=id>
                    <ColorPickerTrigger size=ButtonSize::Sm class="w-full">
                        <InspectorValue />
                    </ColorPickerTrigger>
                    // Vertical hue and opacity tracks beside the area, the compact layout of a design tool's inspector.
                    <ColorPickerContent align=Align::End>
                        <ColorPickerPanel>
                            <div class="flex gap-3">
                                <ColorPickerArea class="h-44 w-auto min-w-0 flex-1" />
                                <ColorPickerSlider
                                    channel=ColorPickerChannel::Hue
                                    orientation=Orientation::Vertical
                                    class="h-44"
                                />
                                <ColorPickerSlider
                                    channel=ColorPickerChannel::Alpha
                                    orientation=Orientation::Vertical
                                    class="h-44"
                                />
                            </div>
                            <ColorPickerFields />
                        </ColorPickerPanel>
                    </ColorPickerContent>
                </ColorPicker>
            </div>
        }
    };
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader>
                <CardTitle>"Rectangle"</CardTitle>
                <CardDescription>"Hero card, 320 by 180"</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-2.5">{PROPERTIES.map(row).collect_view()}</div>
            </CardContent>
        </Card>
    }
}
