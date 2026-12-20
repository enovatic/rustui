use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge12() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::WarningOutline>"Badge"</Badge>
    }
}
