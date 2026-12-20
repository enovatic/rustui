use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile render=As::a().attr("href", "#").attr("aria-label", "Open settings") variant=IconTileVariant::Elevated class="hover:bg-accent focus-visible:ring-ring focus-visible:ring-offset-background transition-colors outline-none focus-visible:ring-2 focus-visible:ring-offset-2">
                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
            </IconTile>
        </div>
    }
}
