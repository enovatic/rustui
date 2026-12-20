use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-12">
            <Slider default_value=[50.0] max=100.0 step=1.0 orientation=Orientation::Vertical class="h-40" />
            <Slider default_value=[25.0, 75.0] max=100.0 step=5.0 orientation=Orientation::Vertical class="h-40" />
        </div>
    }
}
