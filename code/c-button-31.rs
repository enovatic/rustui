use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton31() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Lg>
            "Send Message"
            <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
