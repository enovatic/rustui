use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton29() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link class="group/link-button">
            "View Documentation"
            <Icon icon=lucide::ARROW_UP_RIGHT_ICON decorative=false attr:aria-hidden="true" class="transition-transform group-hover/link-button:rotate-45" />
        </Button>
    }
}
