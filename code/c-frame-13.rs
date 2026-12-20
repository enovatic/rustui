use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame13() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-sm)]">
            <FrameHeader>
                <FrameTitle>"Network Diagnostics"</FrameTitle>
                <FrameDescription>"Analyzing real-time socket connections"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Port Status"</h2>
                <p class="text-muted-foreground text-sm">
                    "Small radius gives a sharp, precise look, perfect for technical dashboards and data grids."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Scan completed"</p>
            </FrameFooter>
        </Frame>
    }
}
