use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge23() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline render=As::a().attr("href", "#")>"Badge"</Badge>
    }
}
