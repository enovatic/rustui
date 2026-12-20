use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-1.5">
            <span class="bg-primary size-2 animate-bounce rounded-full [animation-delay:-0.3s]" />
            <span class="bg-primary size-2 animate-bounce rounded-full [animation-delay:-0.15s]" />
            <span class="bg-primary size-2 animate-bounce rounded-full" />
        </div>
    }
}
