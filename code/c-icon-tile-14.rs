use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <span class="relative inline-flex" aria-hidden="true">
                <IconTile variant=IconTileVariant::Elevated>
                    <Icon icon=lucide::GLOBE_ICON />
                </IconTile>
                <span class="border-background bg-success absolute -end-0.5 -top-0.5 size-3 rounded-full border-2" />
            </span>
        </div>
    }
}
