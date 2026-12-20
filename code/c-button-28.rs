use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton28() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link>
            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
            "Help Center"
        </Button>
    }
}
