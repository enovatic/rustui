use leptos::prelude::*;
use rustui::*;

use std::time::Duration;

const STEPS: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

// Tailwind's blue scale in OKLCH: lightness per step, and chroma relative to 500. The base color becomes 500 and the curve
// bends around its lightness.
const LIGHTNESS: [f64; 11] = [97.0, 93.2, 88.2, 80.9, 70.7, 62.3, 54.6, 48.8, 42.4, 37.9, 28.2];
const CHROMA: [f64; 11] = [0.07, 0.15, 0.28, 0.47, 0.77, 1.0, 1.14, 1.14, 0.93, 0.68, 0.43];

fn build_scale(base: &ColorPickerColor) -> Vec<(u16, String)> {
    let Some(oklch) = parse_color(&format_color(base, ColorPickerFormat::Oklch)) else { return Vec::new() };
    let [lightness, chroma, hue] = oklch.channels;
    let shade = |index: usize| {
        let target = LIGHTNESS[index];
        let l = if index < 5 {
            100.0 - ((100.0 - target) * (100.0 - lightness)) / (100.0 - 62.3)
        } else {
            (target * lightness) / 62.3
        };
        let color = ColorPickerColor::new(ColorPickerColorSpace::Oklch, [l, chroma * CHROMA[index], hue]);
        (STEPS[index], format_color(&color, ColorPickerFormat::Hex))
    };
    (0..STEPS.len()).map(shade).collect()
}

#[component]
pub fn CColorPicker14() -> impl IntoView {
    let base = RwSignal::new(Some("#7c3aed".to_string()));
    let clipboard = use_clipboard(Duration::ZERO);
    let scale = Memo::new(move |_| {
        base.get().as_deref().and_then(parse_color).map(|color| build_scale(&color)).unwrap_or_default()
    });
    let css = move || {
        let line = |(step, value): &(u16, String)| format!("--brand-{step}: {value};");
        scale.with(|scale| scale.iter().map(line).collect::<Vec<_>>().join("\n"))
    };
    let rebase = move |next| {
        base.set(next);
        clipboard.clear();
    };
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Brand scale"</CardTitle>
                <CardDescription>"11 shades from one base color."</CardDescription>
                <CardAction>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=Signal::derive(move || scale.read().is_empty())
                        on:click=move |_| clipboard.copy(untrack(css))
                    >
                        {move || if clipboard.copied() { "Copied" } else { "Copy CSS" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-5">
                    <Field>
                        <FieldLabel html_for="brand-base">"Base color"</FieldLabel>
                        <ColorPicker id="brand-base" value=base on_value_change=rebase>
                            <ColorPickerInput />
                            <ColorPickerContent />
                        </ColorPicker>
                    </Field>
                    <ol class="grid grid-cols-11 gap-1">
                        <For each=move || scale.get() key=|shade| shade.clone() let((step, value))>
                            <li class="flex flex-col items-center gap-1.5">
                                <ColorPickerSwatch
                                    color=value.clone()
                                    label=format!("{step}, {value}")
                                    class="h-10 w-full"
                                />
                                <span class="text-muted-foreground text-[0.625rem] tabular-nums">{step}</span>
                            </li>
                        </For>
                    </ol>
                    <span role="status" class="sr-only">
                        {move || clipboard.copied().then_some("CSS variables copied")}
                    </span>
                </div>
            </CardContent>
        </Card>
    }
}
