use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge25() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <img src="https://flagcdn.com/us.svg" alt="US" width="18" height="18" class="rounded-xs" />
            "USA"
        </Badge>
    }
}
