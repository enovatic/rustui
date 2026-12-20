use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated class="size-14" attr:aria-hidden="true">
                <Icon icon=lucide::IMAGE_ICON class="size-7" />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="[--icon-tile-icon-size:--spacing(7)] [--icon-tile-size:--spacing(14)]" attr:aria-hidden="true">
                <Icon icon=lucide::SETTINGS2_ICON />
            </IconTile>
        </div>
    }
}
