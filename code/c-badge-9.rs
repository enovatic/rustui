use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge9() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::DestructiveOutline>"Badge"</Badge>
    }
}
