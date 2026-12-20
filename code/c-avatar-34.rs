use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar34() -> impl IntoView {
    view! {
        <Avatar class="relative">
            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
            <AvatarFallback>"JB"</AvatarFallback>
            <AvatarBadge class="bg-green-500" />
            <span class="border-background absolute -top-2 -right-2 flex size-5 items-center justify-center rounded-full border-2 bg-red-500 text-xs font-medium text-white">
                "3"
            </span>
        </Avatar>
    }
}
