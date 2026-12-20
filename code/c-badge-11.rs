use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge11() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::SuccessOutline>"Badge"</Badge>
    }
}
