use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton30() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Lg>
            <Icon icon=lucide::ZAP_ICON decorative=false attr:aria-hidden="true" />
            "Upgrade Now"
        </Button>
    }
}
