use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge7() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>"Badge"</Badge>
    }
}
