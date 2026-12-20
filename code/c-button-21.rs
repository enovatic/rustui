use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton21() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>
            "Logout"
            <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
