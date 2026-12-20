use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider3() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[10.0, 40.0, 80.0] max=100.0 step=10.0 />
        </div>
    }
}
