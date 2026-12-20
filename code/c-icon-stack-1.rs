use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <IconStack attr:aria-hidden="true">
                <Icon icon=lucide::LAYERS_ICON class="size-4" />
            </IconStack>
        </div>
    }
}
