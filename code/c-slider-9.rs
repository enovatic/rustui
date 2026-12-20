use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider9() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <Label class="text-sm font-medium">"Storage"</Label>
            <Slider default_value=15.0 max=35.0 min=5.0 />
            <span aria-hidden="true" class="text-muted-foreground flex w-full items-center justify-between text-xs font-medium">
                <span>"5 GB"</span>
                <span>"20 GB"</span>
                <span>"35 GB"</span>
            </span>
        </div>
    }
}
