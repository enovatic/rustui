use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTextarea2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Textarea attr:placeholder="Type your message here…" attr:aria-invalid="true" class="w-full" />
        </div>
    }
}
