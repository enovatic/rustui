use leptos::prelude::*;
use rustui::*;

fn label(temperature: f64) -> &'static str {
    match temperature {
        t if t <= 3000.0 => "Warm",
        t if t <= 4500.0 => "Neutral",
        t if t <= 5500.0 => "Daylight",
        _ => "Cool",
    }
}

#[component]
pub fn CSlider8() -> impl IntoView {
    let temperature = RwSignal::new(4500.0);
    let change = move |next: Vec<f64>| temperature.set(next[0]);
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <div class="flex items-center justify-between">
                <Label class="text-sm font-medium">"Color Temperature"</Label>
                <span class="text-muted-foreground text-xs font-medium tabular-nums">
                    {move || temperature.get()} "K · " {move || label(temperature.get())}
                </span>
            </div>
            <div
                class="h-2 rounded-full"
                style="background:linear-gradient(to right, #ff8a2b, #ffd4a3, #fff5e6, #e8f0ff, #a3c9ff)"
            />
            <Slider
                value=Signal::derive(move || vec![temperature.get()])
                on_value_change=change
                min=2700.0
                max=6500.0
                step=100.0
            />
        </div>
    }
}
