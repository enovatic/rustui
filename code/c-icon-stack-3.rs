use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack3() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-end justify-center gap-7">
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-foreground">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-muted-foreground" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Neutral"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-primary">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-primary" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Primary"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-success">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-success" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Success"</span>
            </div>
            <div class="flex flex-col items-center gap-2">
                <IconStack attr:aria-hidden="true" class="text-warning">
                    <Icon icon=lucide::SPARKLES_ICON class="size-4 text-warning" />
                </IconStack>
                <span class="text-muted-foreground text-sm">"Warning"</span>
            </div>
        </div>
    }
}
