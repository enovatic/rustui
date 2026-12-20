use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton5() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
    }
}
