use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Solid class="" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-info text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-success text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-warning text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Solid class="bg-destructive text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
        </div>
    }
}
