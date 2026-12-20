use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton35() -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    view! {
        <Button variant=ButtonVariant::Ghost on:click=move |_| is_expanded.set(!is_expanded.get())>
            {move || if is_expanded.get() { "Show less" } else { "Show more" }}
            {move || if is_expanded.get() { view! {
                        <Icon icon=lucide::CHEVRON_UP_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() } else { view! {
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
            }.into_any() }}
        </Button>
    }
}
