use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CProgress3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=70.0 class="**:data-[slot=progress-track]:h-3">
                <ProgressLabel>"Large progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}
