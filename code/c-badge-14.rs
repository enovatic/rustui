use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge14() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::DestructiveLight>"Badge"</Badge>
    }
}
