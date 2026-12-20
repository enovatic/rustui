use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame2() -> impl IntoView {
    view! {
        <Frame class="w-full">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Separated panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Separated panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
        </Frame>
    }
}
