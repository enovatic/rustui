use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CProgress7() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs space-y-4">
            <div class="flex items-center justify-between">
                <span class="text-sm font-medium">"Setup Progress"</span>
                <span class="text-muted-foreground text-xs">
                    "2"
                    {" of "}
                    {"4"}
                    {" steps"}
                </span>
            </div>
            <Progress value=50.0 />
            <div class="flex flex-col gap-2">
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false class="text-success size-4" attr:aria-hidden="true" />
                    <span class="text-foreground">"Account"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false class="text-success size-4" attr:aria-hidden="true" />
                    <span class="text-foreground">"Profile"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                    <span class="text-muted-foreground">"Preferences"</span>
                </div>
                <div class="flex items-center gap-2 text-sm">
                    <Icon icon=lucide::CIRCLE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                    <span class="text-muted-foreground">"Review"</span>
                </div>
            </div>
        </div>
    }
}
