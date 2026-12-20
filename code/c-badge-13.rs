use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge13() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::PrimaryLight>"Badge"</Badge>
    }
}
