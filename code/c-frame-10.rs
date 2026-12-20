use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame10() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Sm class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Database Overview"</FrameTitle>
                <FrameDescription>"Monitoring system health and performance"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Live Connections"</h2>
                <p class="text-muted-foreground text-sm">
                    "Small spacing provides a balanced layout for sidebar widgets and secondary dashboards."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Status: Operational"</p>
            </FrameFooter>
        </Frame>
    }
}
