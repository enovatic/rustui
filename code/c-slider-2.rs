use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider2() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[50.0] max=100.0 step=1.0 disabled=true />
        </div>
    }
}
