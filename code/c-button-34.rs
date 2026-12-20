use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton34() -> impl IntoView {
    view! {
        <Button>
            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
            "Login with Email"
        </Button>
    }
}
