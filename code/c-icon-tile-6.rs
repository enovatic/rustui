use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Outline size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::GLOBE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Lg radius=IconTileRadius::Full attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
        </div>
    }
}
