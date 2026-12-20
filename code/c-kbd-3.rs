use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CKbd3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <KbdGroup>
                <Kbd>
                    <Icon icon=lucide::ARROW_LEFT_ICON />
                    "Left"
                </Kbd>
                <Kbd>
                    <Icon icon=lucide::CIRCLE_DASHED_ICON />
                    "Voice Enabled"
                </Kbd>
            </KbdGroup>
        </div>
    }
}
