use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton33() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost attr:aria-invalid="true">"Invalid Ghost"</Button>
    }
}
