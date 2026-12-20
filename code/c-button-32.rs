use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton32() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-invalid="true">"Invalid Outline"</Button>
    }
}
