use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CMarker1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Marker>
                <MarkerContent>"Read 14 files under src/billing"</MarkerContent>
            </Marker>
            <Marker variant=MarkerVariant::Separator>
                <MarkerContent>"Planning"</MarkerContent>
            </Marker>
            <Marker variant=MarkerVariant::Border>
                <MarkerContent>"Wrote 3 files, 128 lines changed"</MarkerContent>
            </Marker>
        </div>
    }
}
