use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
