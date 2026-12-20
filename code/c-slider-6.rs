use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider6() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[25.0, 75.0] max=100.0 step=5.0 />
        </div>
    }
}
