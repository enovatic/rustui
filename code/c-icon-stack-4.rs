use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconStack attr:aria-hidden="true" class="text-primary h-24 w-22">
                <span class="bg-background text-primary flex size-8 items-center justify-center rounded-full border shadow-xs">
                    <Icon icon=lucide::CHECK_ICON class="size-4" />
                </span>
            </IconStack>
        </div>
    }
}
