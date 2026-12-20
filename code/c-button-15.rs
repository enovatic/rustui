use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton15() -> impl IntoView {
    view! {
        <Button attr:aria-invalid="true">"Invalid State"</Button>
    }
}
