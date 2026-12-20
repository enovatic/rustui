use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame7() -> impl IntoView {
    view! {
        <Frame dense=true class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Inventory Check"</FrameTitle>
                <FrameDescription>"Real-time stock monitoring"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Warehouse A"</h2>
                <p class="text-muted-foreground text-sm">
                    "Dense mode removes outer padding for a more compact appearance."
                </p>
            </FramePanel>
        </Frame>
    }
}
