use leptos::prelude::*;
use rustui::*;

const MIN: f64 = 0.0;
const MAX: f64 = 100.0;

#[component]
pub fn CSlider11() -> impl IntoView {
    let value = RwSignal::new(50.0);
    let place = move || {
        let percentage = (value.get() - MIN) / (MAX - MIN) * 100.0;
        format!("left:{percentage}%;transform:translateX(-50%)")
    };
    let change = move |next: Vec<f64>| value.set(next[0]);
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <Label class="text-sm font-medium">"Volume"</Label>
            <div class="relative pt-7">
                <div
                    class="bg-foreground text-background absolute top-0 rounded px-2 py-0.5 text-xs font-semibold tabular-nums"
                    style=place
                >
                    {value}
                    "%"
                    <div class="bg-foreground absolute -bottom-1 left-1/2 size-2 -translate-x-1/2 rotate-45" />
                </div>
                <Slider
                    value=Signal::derive(move || vec![value.get()])
                    on_value_change=change
                    min=MIN
                    max=MAX
                    step=1.0
                />
            </div>
        </div>
    }
}
