use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-6">
            <Spinner />
        </div>
    }
}
