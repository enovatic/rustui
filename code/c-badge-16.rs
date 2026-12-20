use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge16() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoLight>"Badge"</Badge>
    }
}
