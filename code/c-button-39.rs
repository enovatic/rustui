use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton39() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="relative gap-2" attr:aria-label="Inbox (8 unread)">
            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
            "Inbox"
            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm class="absolute -top-1.5 -right-2 rounded-full px-1" attr:aria-hidden="true">
                "8"
            </Badge>
        </Button>
    }
}
