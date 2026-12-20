use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge19() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-6">
            <div class="flex items-center gap-2.5">
                <Badge size=BadgeSize::Sm radius=BadgeRadius::Full>"3"</Badge>
                <Badge size=BadgeSize::Default radius=BadgeRadius::Full>"3"</Badge>
                <Badge size=BadgeSize::Lg radius=BadgeRadius::Full>"3"</Badge>
            </div>
            <div class="flex items-center gap-2.5">
                <Badge size=BadgeSize::Sm radius=BadgeRadius::Full>"New"</Badge>
                <Badge radius=BadgeRadius::Full>"New"</Badge>
                <Badge size=BadgeSize::Lg radius=BadgeRadius::Full>"New"</Badge>
            </div>
            <div class="flex items-center gap-2.5">
                <Badge size=BadgeSize::Sm radius=BadgeRadius::Full variant=BadgeVariant::Outline>"New"</Badge>
                <Badge radius=BadgeRadius::Full variant=BadgeVariant::Secondary>"New"</Badge>
                <Badge size=BadgeSize::Lg radius=BadgeRadius::Full variant=BadgeVariant::SuccessLight>
                    "New"
                </Badge>
            </div>
        </div>
    }
}
