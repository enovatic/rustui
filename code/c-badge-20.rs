use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBadge20() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <Icon icon=lucide::CHECK_ICON />
            "Badge"
        </Badge>
    }
}
