use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton20() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>
            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
            "Settings"
        </Button>
    }
}
