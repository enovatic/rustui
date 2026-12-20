use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CProgress1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Progress value=56.0>
                <ProgressLabel>"Upload progress"</ProgressLabel>
                <ProgressValue />
            </Progress>
        </div>
    }
}
