use leptos::prelude::*;
use rustui::*;
use std::time::Duration;

#[component]
pub fn CAvatar30() -> impl IntoView {
    let loading = RwSignal::new(true);
    Effect::new(move |_| {
        let toggle = move || loading.update(|loading| *loading = !*loading);
        if let Ok(timer) = set_interval_with_handle(toggle, Duration::from_secs(2)) {
            on_cleanup(move || timer.clear());
        }
    });
    view! {
        <div class="relative">
            <Avatar>
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Show when=move || loading.get()>
                <div class="bg-background/60 absolute inset-0 flex items-center justify-center rounded-full">
                    <Spinner class="text-primary" />
                </div>
            </Show>
        </div>
    }
}
