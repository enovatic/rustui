use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMarker6() -> impl IntoView {
    let reverted = RwSignal::new(false);
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-4">
            <Marker render=As::a().attr("href", "#")>
                <MarkerIcon>
                    <Icon icon=lucide::GIT_MERGE_ICON />
                </MarkerIcon>
                <MarkerContent>"Review pull request #412"</MarkerContent>
            </Marker>
            <Marker render=As::a().attr("href", "#")>
                <MarkerIcon>
                    <Icon icon=lucide::FILE_TEXT_ICON />
                </MarkerIcon>
                <MarkerContent>"Open the diff for rate-limit.ts"</MarkerContent>
            </Marker>
            <Marker render=As::button().attr("type", "button").with_class("hover:text-foreground transition-colors").on_click(move || reverted.set(!reverted.get()))>
                <MarkerIcon>
                    {move || if reverted.get() { view! {
                                <Icon icon=lucide::CHECK_ICON />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::ROTATE_CCW_ICON />
                    }.into_any() }}
                </MarkerIcon>
                <MarkerContent>
                    {move || if reverted.get() { "Undo the revert" } else { "Revert this change" }}
                </MarkerContent>
            </Marker>
            <span role="status" aria-live="polite" class="sr-only">
                {move || (reverted.get()).then_some("Change reverted")}
            </span>
        </div>
    }
}
