use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMarker2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-3">
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::GIT_BRANCH_ICON />
                </MarkerIcon>
                <MarkerContent>"Checked out fix/rate-limit-window"</MarkerContent>
            </Marker>
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::SEARCH_ICON />
                </MarkerIcon>
                <MarkerContent>"Searched 214 files for rateLimit("</MarkerContent>
            </Marker>
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::FILE_TEXT_ICON />
                </MarkerIcon>
                <MarkerContent>"Read src/lib/rate-limit.ts"</MarkerContent>
            </Marker>
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::PENCIL_ICON />
                </MarkerIcon>
                <MarkerContent>"Edited src/lib/rate-limit.ts, 2 hunks"</MarkerContent>
            </Marker>
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::TERMINAL_ICON />
                </MarkerIcon>
                <MarkerContent>"Ran pnpm test rate-limit"</MarkerContent>
            </Marker>
            <Marker>
                <MarkerIcon>
                    <Icon icon=lucide::BOOK_OPEN_ICON />
                </MarkerIcon>
                <MarkerContent>"Read the Upstash quota docs"</MarkerContent>
            </Marker>
        </div>
    }
}
