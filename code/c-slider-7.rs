use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider7() -> impl IntoView {
    let value = RwSignal::new(50.0);
    let typed = move |ev| {
        let text = event_target_value(&ev);
        let number = if text.trim().is_empty() { Ok(0.0) } else { text.trim().parse::<f64>() };
        if let Ok(number) = number
            && (0.0..=100.0).contains(&number)
        {
            value.set(number);
        }
    };
    let text = move || value.get().to_string();
    let change = move |next: Vec<f64>| value.set(next[0]);
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <div class="flex items-center justify-between">
                <Label html_for="slider-input" class="text-sm font-medium">
                    "Opacity"
                </Label>
                <div class="flex items-center gap-1.5">
                    <Input
                        attr:id="slider-input"
                        r#type="number"
                        prop:value=text
                        attr:value=text
                        on:input=typed
                        attr:min="0"
                        attr:max="100"
                        class="h-8 w-16 text-center text-sm tabular-nums"
                    />
                    <span class="text-muted-foreground text-xs">"%"</span>
                </div>
            </div>
            <Slider
                value=Signal::derive(move || vec![value.get()])
                on_value_change=change
                max=100.0
                step=1.0
            />
        </div>
    }
}
