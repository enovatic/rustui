use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar8() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="top-0 right-0 bg-green-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-yellow-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-destructive top-0 right-auto left-0" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
                <AvatarBadge class="right-auto left-0 bg-blue-500" />
            </Avatar>
        </div>
    }
}
