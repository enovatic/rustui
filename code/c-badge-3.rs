use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge3() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive>"Badge"</Badge>
    }
}
