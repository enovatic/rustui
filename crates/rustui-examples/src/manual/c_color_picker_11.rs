use leptos::prelude::*;
use rustui::*;

const CHANNELS: [(ColorPickerChannel, &str); 4] = [
    (ColorPickerChannel::Red, "R"),
    (ColorPickerChannel::Green, "G"),
    (ColorPickerChannel::Blue, "B"),
    (ColorPickerChannel::Alpha, "A"),
];

#[component]
pub fn CColorPicker11() -> impl IntoView {
    let value = RwSignal::new(Some("rgb(244 63 94 / 0.85)".to_string()));
    let row = |(channel, short): (ColorPickerChannel, &'static str)| {
        view! {
            <div class="grid grid-cols-[1rem_1fr_4rem] items-center gap-3">
                <span aria-hidden="true" class="text-muted-foreground text-xs font-medium">
                    {short}
                </span>
                <ColorPickerSlider channel=channel />
                <InputGroup>
                    <ColorPickerChannelInput channel=channel />
                </InputGroup>
            </div>
        }
    };
    view! {
        <Card class="w-full max-w-sm">
            <CardContent>
                <div class="flex flex-col gap-5">
                    <ColorPicker
                        value=value
                        on_value_change=move |next| value.set(next)
                        alpha=true
                        format=ColorPickerFormat::Rgb
                        label="Mixed color"
                    >
                        <div class="flex items-center gap-3">
                            <ColorPickerSwatch shape=ColorPickerSwatchShape::Circle class="size-10" />
                            <div class="flex min-w-0 flex-col">
                                <span class="text-sm font-medium">"Channel mixer"</span>
                                <span class="text-muted-foreground font-mono text-xs">
                                    <ColorPickerValue />
                                </span>
                            </div>
                        </div>
                        // Each track shows the range its channel can reach from here: dragging red redraws the green and
                        // blue tracks with it.
                        <div class="grid gap-3">{CHANNELS.map(row).collect_view()}</div>
                    </ColorPicker>
                </div>
            </CardContent>
        </Card>
    }
}
