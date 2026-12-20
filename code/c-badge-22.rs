use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge22() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoLight>
            <span class="ms-0.25 size-1.25 rounded-full! bg-[currentColor]" />
            " "
            {"Badge"}
        </Badge>
    }
}
