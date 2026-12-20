use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Textarea attr:placeholder="Type your message here…" class="w-full" />
        </div>
    }
}
