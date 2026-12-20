use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton23() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>
            "Confirm Removal"
            <Icon icon=lucide::CIRCLE_ALERT_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
