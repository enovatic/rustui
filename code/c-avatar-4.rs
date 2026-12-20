use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar4() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="rounded-md after:rounded-md">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-md" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar class="rounded-lg after:rounded-lg">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-lg" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar class="rounded-lg after:rounded-xl">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-xl" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
        </div>
    }
}
