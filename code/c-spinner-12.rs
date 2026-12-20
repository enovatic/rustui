use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <Spinner class="size-4 text-blue-500" />
            <Spinner class="size-4 text-green-500" />
            <Spinner class="size-4 text-red-500" />
            <Spinner class="size-4 text-yellow-500" />
            <Spinner class="size-4 text-purple-500" />
        </div>
    }
}
