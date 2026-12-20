use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton12() -> impl IntoView {
    view! {
        <Button>
            "Get Started"
            <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
