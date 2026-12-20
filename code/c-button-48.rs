use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton48() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Icon variant=ButtonVariant::Outline class="relative" attr:aria-label="Notifications (8)">
            <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-1 -right-1 rounded-full px-1" attr:aria-hidden="true">
                "8"
            </Badge>
        </Button>
    }
}
