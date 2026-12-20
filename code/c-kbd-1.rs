use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CKbd1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Kbd>"Ctrl"</Kbd>
            <Kbd>"⌘K"</Kbd>
            <Kbd>"Ctrl + B"</Kbd>
        </div>
    }
}
