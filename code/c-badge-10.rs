use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge10() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoOutline>"Badge"</Badge>
    }
}
