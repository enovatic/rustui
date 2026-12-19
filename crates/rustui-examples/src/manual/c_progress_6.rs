use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CProgress6() -> impl IntoView {
    let value = RwSignal::new(50.0);
    let change = move |next: Vec<f64>| value.set(next[0]);
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-6">
            <Progress value=value />
            <Slider
                value=Signal::derive(move || vec![value.get()])
                on_value_change=change
                min=0.0
                max=100.0
                step=1.0
            />
        </div>
    }
}
