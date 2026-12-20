use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton49() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link render=As::a().attr("href", "#")>
            <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:data-icon="inline-start" attr:aria-hidden="true" />
            "Go back"
        </Button>
    }
}
