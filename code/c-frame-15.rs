use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame15() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-lg)]">
            <FrameHeader>
                <FrameTitle>"Team Collaboration"</FrameTitle>
                <FrameDescription>"Invite and manage workspace members"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Active Members"</h2>
                <p class="text-muted-foreground text-sm">
                    "Large radius offers a modern, friendly appearance for social and collaborative interfaces."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"3 members online"</p>
            </FrameFooter>
        </Frame>
    }
}
