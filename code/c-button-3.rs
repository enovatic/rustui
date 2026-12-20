use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton3() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>"Outline"</Button>
    }
}
