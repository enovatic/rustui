use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame16() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Default Layout"</FrameTitle>
                <FrameDescription>"Standard component curvature"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Standard Settings"</h2>
                <p class="text-muted-foreground text-sm">
                    "The default radius matches the overall design system for consistent application feel."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"System default applied"</p>
            </FrameFooter>
        </Frame>
    }
}
