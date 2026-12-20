use leptos::prelude::*;
use rustui::*;

const CHANNELS: [(ColorPickerChannel, &str); 3] =
    [(ColorPickerChannel::Lightness, "L"), (ColorPickerChannel::Chroma, "C"), (ColorPickerChannel::Hue, "H")];

#[component]
pub fn CColorPicker6() -> impl IntoView {
    // Tailwind's blue-500, a P3 color: its chroma runs past sRGB.
    let primary = RwSignal::new(Some("oklch(62.3% 0.214 259.815)".to_string()));
    let color = Memo::new(move |_| primary.get().as_deref().and_then(parse_color));
    // The preview re-points the theme tokens themselves, so the Button and the Badge below render exactly as they would
    // with this --primary.
    let foreground = move || color.get().map(|color| get_foreground_color(&color));
    let outside = Memo::new(move |_| color.get().is_some_and(|color| !is_color_in_srgb(&color)));
    let css = move || format!("--primary: {};", primary.get().unwrap_or_else(|| "none".into()));
    let row = |(channel, short): (ColorPickerChannel, &'static str)| {
        view! {
            <div class="grid grid-cols-[1rem_1fr_4.5rem] items-center gap-3">
                <span aria-hidden="true" class="text-muted-foreground text-xs font-medium">
                    {short}
                </span>
                <ColorPickerSlider channel=channel color_space=ColorPickerColorSpace::Oklch />
                <InputGroup>
                    <ColorPickerChannelInput channel=channel color_space=ColorPickerColorSpace::Oklch />
                </InputGroup>
            </div>
        }
    };
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Primary color"</CardTitle>
                <CardDescription>
                    "Tune the --primary token in OKLCH, the format shadcn and Tailwind v4 themes use."
                </CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-5">
                    <ColorPicker
                        value=primary
                        on_value_change=move |next| primary.set(next)
                        format=ColorPickerFormat::Oklch
                        label="Primary color"
                    >
                        <div class="grid gap-3">{CHANNELS.map(row).collect_view()}</div>
                        <InputGroup>
                            <InputGroupInput
                                attr:readonly=true
                                attr:value=css
                                prop:value=css
                                attr:aria-label="CSS variable"
                            />
                            <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                <ColorPickerCopy size=ButtonSize::IconXs />
                            </InputGroupAddon>
                        </InputGroup>
                    </ColorPicker>
                    <div
                        class="flex flex-wrap items-center gap-3"
                        style:--primary=move || primary.get()
                        style:--primary-foreground=foreground
                    >
                        // Each fills with --primary and draws on --primary-foreground, so all three follow the picked color.
                        <Button>"Save changes"</Button>
                        <Badge>"New"</Badge>
                        <div class="flex items-center gap-2">
                            <Checkbox id="primary-notify" default_checked=true />
                            <Label html_for="primary-notify">"Notify team"</Label>
                        </div>
                        {move || {
                            outside
                                .get()
                                .then(|| {
                                    view! {
                                        <Badge variant=BadgeVariant::WarningLight class="ms-auto">
                                            "Outside sRGB"
                                        </Badge>
                                    }
                                })
                        }}
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
