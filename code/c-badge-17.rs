use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge17() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::WarningLight>"Badge"</Badge>
    }
}
