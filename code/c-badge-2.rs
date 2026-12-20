use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge2() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>"Badge"</Badge>
    }
}
