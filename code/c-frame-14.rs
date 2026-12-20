use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame14() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-md)]">
            <FrameHeader>
                <FrameTitle>"Media Library"</FrameTitle>
                <FrameDescription>"Manage your assets and downloads"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Storage Capacity"</h2>
                <p class="text-muted-foreground text-sm">
                    "Medium radius is a versatile middle ground between sharp and rounded aesthetics."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"75% of 100GB used"</p>
            </FrameFooter>
        </Frame>
    }
}
