use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton27() -> impl IntoView {
    view! {
        <Button render=As::a().attr("href", "/")>"Back to Home"</Button>
    }
}
