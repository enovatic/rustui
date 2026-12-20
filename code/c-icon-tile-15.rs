use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Soft class="" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-info-foreground dark:text-info" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-success-foreground dark:text-success" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-warning-foreground dark:text-warning" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Soft class="text-destructive-foreground dark:text-destructive" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
        </div>
    }
}
