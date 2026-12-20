use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame6() -> impl IntoView {
    view! {
        <Frame class="w-full" variant=FrameVariant::Ghost>
            <FrameHeader>
                <FrameTitle>"No Outer Border"</FrameTitle>
                <FrameDescription>
                    r#"This frame uses variant="ghost" to remove the outer border."#
                </FrameDescription>
            </FrameHeader>
            <FramePanel>
                <p class="text-muted-foreground text-sm">
                    "The outer container of this frame has no border, only the background and panels are visible."
                </p>
            </FramePanel>
        </Frame>
    }
}
