use leptos::prelude::*;
use rustui::*;

const ANSWERS: [(&str, &str); 5] = [("😡", "Awful"), ("🙁", "Poor"), ("😐", "Okay"), ("🙂", "Good"), ("😍", "Amazing")];

#[component]
pub fn CSlider12() -> impl IntoView {
    let value = RwSignal::new(3.0);
    let answer = move || ANSWERS[value.get() as usize - 1];
    let change = move |next: Vec<f64>| value.set(next[0]);
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-3">
            <Label class="text-sm font-medium">"Rate your experience"</Label>
            <div class="flex items-center gap-3">
                <Slider
                    value=Signal::derive(move || vec![value.get()])
                    on_value_change=change
                    min=1.0
                    max=5.0
                    step=1.0
                />
                <span class="text-2xl" aria-hidden="true">
                    {move || answer().0}
                </span>
            </div>
            <span class="text-muted-foreground text-center text-xs font-medium">{move || answer().1}</span>
        </div>
    }
}
