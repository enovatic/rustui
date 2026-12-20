use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CKbd2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <KbdGroup>
                <Kbd>"Ctrl"</Kbd>
                <Kbd>"Shift"</Kbd>
                <Kbd>"P"</Kbd>
            </KbdGroup>
        </div>
    }
}
