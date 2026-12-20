use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CIconTile9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <IconTile variant=IconTileVariant::Elevated class="text-xs font-medium">"AK"</IconTile>
            <IconTile variant=IconTileVariant::Outline radius=IconTileRadius::Full class="text-muted-foreground text-xs font-medium">
                "12"
            </IconTile>
        </div>
    }
}
