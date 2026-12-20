use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton16() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>"Github"</Button>
    }
}
