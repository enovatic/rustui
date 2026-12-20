use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFrame8() -> impl IntoView {
    view! {
        <Frame stacked=true class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Server Logs"</FrameTitle>
                <FrameDescription>"Recent activity and errors"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Auth Service"</h2>
                <p class="text-muted-foreground text-sm">"Successfully logged in user: admin"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Database"</h2>
                <p class="text-muted-foreground text-sm">"Query execution time: 12ms"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Storage"</h2>
                <p class="text-muted-foreground text-sm">"Upload complete: image.png"</p>
            </FramePanel>
        </Frame>
    }
}
