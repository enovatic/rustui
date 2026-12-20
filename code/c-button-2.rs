use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton2() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
    }
}
