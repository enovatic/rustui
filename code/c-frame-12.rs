use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame12() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Lg class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"System Analytics"</FrameTitle>
                <FrameDescription>"Global traffic and usage patterns"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Performance Metrics"</h2>
                <p class="text-muted-foreground text-sm">
                    "Large spacing creates a focused, airy feel suitable for marketing pages or empty states."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"View full report"</p>
            </FrameFooter>
        </Frame>
    }
}
