use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton4() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
    }
}
