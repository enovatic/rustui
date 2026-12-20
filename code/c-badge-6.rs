use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge6() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Warning>"Badge"</Badge>
    }
}
