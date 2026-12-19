use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider5() -> impl IntoView {
    let value = RwSignal::new(vec![0.3, 0.7]);
    let shown = move |index: usize| value.with(|value| value.get(index).map(|v| format!("{v:.1}")));
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <div class="flex items-center justify-between gap-2">
                <Label html_for="slider-controlled" class="text-sm font-medium">
                    "Controlled Range"
                </Label>
                <span class="text-secondary-foreground text-xs font-semibold">
                    {move || shown(0)} " – " {move || shown(1)}
                </span>
            </div>
            <Slider
                id="slider-controlled"
                value=value
                on_value_change=move |next| value.set(next)
                min=0.0
                max=1.0
                step=0.1
            />
        </div>
    }
}
