use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            "Options"
            <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
