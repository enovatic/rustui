use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton38() -> impl IntoView {
    view! {
        <Button class="pe-0" variant=ButtonVariant::Outline>
            <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
            "Star"
            <span class="text-muted-foreground before:bg-border relative ms-1 px-2 text-xs font-medium before:absolute before:inset-0 before:left-0 before:w-px">
                "589"
            </span>
        </Button>
    }
}
