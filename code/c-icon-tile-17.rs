use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile17() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <IconTile variant=IconTileVariant::Elevated class="bg-indigo-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-amber-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::MESSAGE_SQUARE_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-emerald-600 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::SETTINGS2_ICON />
            </IconTile>
            <IconTile variant=IconTileVariant::Elevated class="bg-rose-500 text-white" attr:aria-hidden="true">
                <Icon icon=lucide::CIRCLE_ALERT_ICON />
            </IconTile>
        </div>
    }
}
