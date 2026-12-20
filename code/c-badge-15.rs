use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge15() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::SuccessLight>"Badge"</Badge>
    }
}
