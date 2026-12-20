use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton24() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconXs variant=ButtonVariant::Outline attr:aria-label="Close">
            <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
