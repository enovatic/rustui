use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Outline attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Frame attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}
