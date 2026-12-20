use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMarker4() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-md">
            <CardHeader>
                <CardTitle>"Agent run"</CardTitle>
                <CardDescription>"auth-rate-limit, 1m 48s"</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-2">
                    <Marker variant=MarkerVariant::Separator>
                        <MarkerContent>"Plan"</MarkerContent>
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
                            <Icon icon=lucide::LIST_CHECKS_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Drafted a 3 step plan"</MarkerContent>
                    </Marker>
                    <Marker variant=MarkerVariant::Separator>
                        <MarkerContent>"Edit"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::PENCIL_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Widened the window to 60s"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::CODE_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Wired the limiter into the send route"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::GIT_BRANCH_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Committed to fix/rate-limit-window"</MarkerContent>
                    </Marker>
                    <Marker variant=MarkerVariant::Separator>
                        <MarkerContent>"Verify"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::TERMINAL_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Ran pnpm test rate-limit"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::FLASK_CONICAL_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Confirmed the 429 no longer fires"</MarkerContent>
                    </Marker>
                </div>
            </CardContent>
        </Card>
    }
}
