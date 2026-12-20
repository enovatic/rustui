use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton45() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="gap-2" attr:aria-label="Messages (12)">
            "Messages"
            <Badge variant=BadgeVariant::DestructiveOutline size=BadgeSize::Sm attr:aria-hidden="true">
                "12"
            </Badge>
        </Button>
    }
}
