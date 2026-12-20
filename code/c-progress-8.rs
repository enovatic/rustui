use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

const COLORS: [&str; 5] = [
    "**:data-[slot=progress-indicator]:bg-green-500",
    "**:data-[slot=progress-indicator]:bg-yellow-500",
    "**:data-[slot=progress-indicator]:bg-fuchsia-500",
    "**:data-[slot=progress-indicator]:bg-indigo-500",
    "**:data-[slot=progress-indicator]:bg-violet-500",
];

#[component]
pub fn CProgress8() -> impl IntoView {
    let progress = RwSignal::new(45.0);
    Effect::new(move |_| {
        if let Ok(timer) = set_timeout_with_handle(move || progress.set(75.0), Duration::from_millis(500)) {
            on_cleanup(move || timer.clear());
        }
    });
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-6">
            {COLORS.map(|color| view! { <Progress value=progress class=color /> }).collect_view()}
        </div>
    }
}
