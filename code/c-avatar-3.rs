use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar3() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar size=AvatarSize::Sm>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
        </div>
    }
}
