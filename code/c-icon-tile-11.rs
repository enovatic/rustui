use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile11() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs">
            <FramePanel class="flex flex-col gap-3">
                <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg attr:aria-hidden="true">
                    <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
                </IconTile>
                <div class="flex flex-col gap-1">
                    <h3 class="text-sm font-medium">"Unified dashboard"</h3>
                    <p class="text-muted-foreground text-xs">
                        "Track every project, deployment and metric from a single workspace."
                    </p>
                </div>
            </FramePanel>
        </Frame>
    }
}
