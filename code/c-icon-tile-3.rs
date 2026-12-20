use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile variant=IconTileVariant::Frame attr:aria-hidden="true">
                <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
            </IconTile>
        </div>
    }
}
