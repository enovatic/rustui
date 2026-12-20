use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge5() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Info>"Badge"</Badge>
    }
}
