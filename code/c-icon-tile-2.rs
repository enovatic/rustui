use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile variant=IconTileVariant::Elevated attr:aria-hidden="true">
                <Icon icon=lucide::PACKAGE_ICON />
            </IconTile>
        </div>
    }
}
