use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton47() -> impl IntoView {
    view! {
        <Button attr:aria-label="Updates (new)">
            "Updates"
            <Badge variant=BadgeVariant::Success size=BadgeSize::Xs attr:aria-hidden="true">"New"</Badge>
        </Button>
    }
}
