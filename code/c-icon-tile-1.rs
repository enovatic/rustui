use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconTile attr:aria-hidden="true">
                <Icon icon=lucide::FOLDER_ICON />
            </IconTile>
        </div>
    }
}
