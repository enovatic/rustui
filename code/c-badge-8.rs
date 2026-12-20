use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge8() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::PrimaryOutline>"Badge"</Badge>
    }
}
