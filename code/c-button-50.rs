use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton50() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Link class="group/back-button" render=As::a().attr("href", "#")>
            <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:data-icon="inline-start" attr:aria-hidden="true" class="transition-transform duration-200 group-hover/back-button:-translate-x-1" />
            "Go back"
        </Button>
    }
}
