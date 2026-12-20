use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAvatar7() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                <AvatarFallback>"NJ"</AvatarFallback>
                <AvatarBadge>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="bg-success">
                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-warning">
                    <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-info">
                    <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
        </div>
    }
}
