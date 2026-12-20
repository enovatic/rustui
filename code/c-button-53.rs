use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton53() -> impl IntoView {
    view! {
        <Button class="group/sliding relative overflow-hidden rounded-full px-6">
            <span class="inline-flex items-center transition-transform duration-300 group-hover/sliding:-translate-x-2">
                "Get Started"
            </span>
            <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" class="absolute right-2.5 translate-x-8 opacity-0 transition-all duration-300 group-hover/sliding:translate-x-0 group-hover/sliding:opacity-100" />
        </Button>
    }
}
