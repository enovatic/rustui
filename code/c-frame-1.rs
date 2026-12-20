use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame1() -> impl IntoView {
    view! {
        <Frame class="w-full">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Section title 2"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Section footer"</p>
            </FrameFooter>
        </Frame>
    }
}
