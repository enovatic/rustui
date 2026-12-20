use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame19() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm" stacked=true>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Account Snapshot"</h2>
                <p class="text-muted-foreground text-sm">
                    "Active seats, usage limits, and billing status are ready for review."
                </p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Team Activity"</h2>
                <p class="text-muted-foreground text-sm">
                    "24 members signed in this week with no unresolved security alerts."
                </p>
            </FramePanel>
        </Frame>
    }
}
