use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton37() -> impl IntoView {
    view! {
        <Button class="pe-0">
            <Icon icon=lucide::THUMBS_UP_ICON decorative=false attr:aria-hidden="true" />
            "Like"
            <span class="relative ms-1 px-3 text-xs font-medium opacity-80 before:absolute before:inset-0 before:left-0 before:w-px before:bg-[currentColor]/60">
                "456"
            </span>
        </Button>
    }
}
