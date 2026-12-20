use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-8">
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-16 w-14">
                    <Icon icon=lucide::ARCHIVE_ICON class="size-3.5" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Small"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-20 w-18">
                    <Icon icon=lucide::PACKAGE_ICON class="size-4" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Default"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="h-28 w-24">
                    <Icon icon=lucide::LAYERS_ICON class="size-6" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Large"</span>
            </div>
        </div>
    }
}
