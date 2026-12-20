use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton17() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>
            "Open Project"
            <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
