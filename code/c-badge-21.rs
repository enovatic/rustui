use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBadge21() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline class="gap-0.5">
            "Badge"
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-3 hover:bg-transparent">
                <Icon icon=lucide::XICON />
            </Button>
        </Badge>
    }
}
