use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton18() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            "Add Item"
        </Button>
    }
}
