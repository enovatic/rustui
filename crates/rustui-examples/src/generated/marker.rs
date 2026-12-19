// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/marker (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CMarker5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-2">
            <Marker variant=MarkerVariant::Border>
                <MarkerIcon>
                    <Icon icon=lucide::PLUS_ICON />
                </MarkerIcon>
                <MarkerContent>
                    <span class="block truncate font-mono text-xs" title="src/lib/rate-limit.ts">
                        "src/lib/rate-limit.ts"
                    </span>
                </MarkerContent>
                <Badge class="ms-auto" variant=BadgeVariant::SuccessLight>"added"</Badge>
                <span class="shrink-0 text-xs tabular-nums">"+64"</span>
            </Marker>
            <Marker variant=MarkerVariant::Border>
                <MarkerIcon>
                    <Icon icon=lucide::PENCIL_ICON />
                </MarkerIcon>
                <MarkerContent>
                    <span class="block truncate font-mono text-xs" title="src/app/api/send/route.ts">
                        "src/app/api/send/route.ts"
                    </span>
                </MarkerContent>
                <Badge class="ms-auto" variant=BadgeVariant::InfoLight>"modified"</Badge>
                <span class="shrink-0 text-xs tabular-nums">"+18 -4"</span>
            </Marker>
            <Marker variant=MarkerVariant::Border>
                <MarkerIcon>
                    <Icon icon=lucide::PENCIL_ICON />
                </MarkerIcon>
                <MarkerContent>
                    <span class="block truncate font-mono text-xs" title="src/db/schema.ts">
                        "src/db/schema.ts"
                    </span>
                </MarkerContent>
                <Badge class="ms-auto" variant=BadgeVariant::InfoLight>"modified"</Badge>
                <span class="shrink-0 text-xs tabular-nums">"+6 -1"</span>
            </Marker>
            <Marker variant=MarkerVariant::Border>
                <MarkerIcon>
                    <Icon icon=lucide::TRASH2_ICON />
                </MarkerIcon>
                <MarkerContent>
                    <span class="block truncate font-mono text-xs" title="src/lib/legacy-throttle.ts">
                        "src/lib/legacy-throttle.ts"
                    </span>
                </MarkerContent>
                <Badge class="ms-auto" variant=BadgeVariant::DestructiveLight>"removed"</Badge>
                <span class="shrink-0 text-xs tabular-nums">"-91"</span>
            </Marker>
            <Marker variant=MarkerVariant::Default>
                <MarkerIcon>
                    <Icon icon=lucide::PENCIL_ICON />
                </MarkerIcon>
                <MarkerContent>
                    <span class="block truncate font-mono text-xs" title="README.md">"README.md"</span>
                </MarkerContent>
                <Badge class="ms-auto" variant=BadgeVariant::InfoLight>"modified"</Badge>
                <span class="shrink-0 text-xs tabular-nums">"+3"</span>
            </Marker>
        </div>
    }
}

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
