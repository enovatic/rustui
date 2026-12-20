use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge4() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Success>"Badge"</Badge>
    }
}
