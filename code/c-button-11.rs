use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton11() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Icon attr:aria-label="Search">
            <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
