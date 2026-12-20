use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMarker3() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Agent run"</CardTitle>
                <CardDescription>"fix/rate-limit-window"</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col gap-3">
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::CIRCLE_CHECK_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Read src/lib/rate-limit.ts"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::CIRCLE_CHECK_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Reproduced the 429 on staging"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::CIRCLE_CHECK_ICON />
                        </MarkerIcon>
                        <MarkerContent>"Widened the window to 60s"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::XICON />
                        </MarkerIcon>
                        <MarkerContent>"Type check failed in src/db/schema.ts"</MarkerContent>
                        <Badge variant=BadgeVariant::DestructiveLight>"failed"</Badge>
                    </Marker>
                    <Marker attr:role="status">
                        <MarkerIcon>
                            <Spinner class="size-full" />
                        </MarkerIcon>
                        <MarkerContent>
                            <span class="sr-only">"In progress: "</span>
                            <span class="animate-pulse">"Re-running the test suite"</span>
                        </MarkerContent>
                    </Marker>
                </div>
            </CardContent>
        </Card>
    }
}
