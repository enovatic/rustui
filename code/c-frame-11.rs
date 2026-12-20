use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame11() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"User Profile"</FrameTitle>
                <FrameDescription>"Manage your personal account details"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Account Security"</h2>
                <p class="text-muted-foreground text-sm">
                    "Default spacing is the standard for primary application content and main dialogs."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Last login: Today at 4:30 PM"</p>
            </FrameFooter>
        </Frame>
    }
}
