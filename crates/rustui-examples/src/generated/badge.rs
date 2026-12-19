// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/badge (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBadge1() -> impl IntoView {
    view! {
        <Badge>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge2() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge3() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge4() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Success>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge5() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Info>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge6() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Warning>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge7() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge8() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::PrimaryOutline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge9() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::DestructiveOutline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge10() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoOutline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge11() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::SuccessOutline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge12() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::WarningOutline>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge13() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::PrimaryLight>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge14() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::DestructiveLight>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge15() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::SuccessLight>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge16() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoLight>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge17() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::WarningLight>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge18() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2.5">
            <Badge size=BadgeSize::Sm>"Small"</Badge>
            <Badge size=BadgeSize::Default>"Default"</Badge>
            <Badge size=BadgeSize::Lg>"Large"</Badge>
        </div>
    }
}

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

#[component]
pub fn CBadge20() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <Icon icon=lucide::CHECK_ICON />
            "Badge"
        </Badge>
    }
}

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

#[component]
pub fn CBadge23() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline render=As::a().attr("href", "#")>"Badge"</Badge>
    }
}

#[component]
pub fn CBadge24() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <Avatar class="size-3.5">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" />
                <AvatarFallback>"AL"</AvatarFallback>
            </Avatar>
            "Alex"
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-3 hover:bg-transparent">
                <Icon icon=lucide::XICON />
            </Button>
        </Badge>
    }
}

#[component]
pub fn CBadge25() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <img src="https://flagcdn.com/us.svg" alt="US" width="18" height="18" class="rounded-xs" />
            "USA"
        </Badge>
    }
}
