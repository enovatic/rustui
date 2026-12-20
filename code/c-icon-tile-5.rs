use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile5() -> impl IntoView {
    view! {
        <div class="flex items-end justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Xs attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Sm attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Default attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Lg attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated size=IconTileSize::Xl attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}
