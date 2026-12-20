use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CProgress2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=30.0 class="**:data-[slot=progress-track]:h-1">
                <ProgressLabel>"Small progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}
