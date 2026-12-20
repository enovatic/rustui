use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame9() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Xs class="w-full max-w-xs">
            <FrameHeader>
                <FrameTitle>"Project Configuration"</FrameTitle>
                <FrameDescription>"Adjust your environment settings"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Environment Variables"</h2>
                <p class="text-muted-foreground text-sm">
                    "XS spacing is ideal for high-density toolbars and property panels."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Updated 2m ago"</p>
            </FrameFooter>
        </Frame>
    }
}
