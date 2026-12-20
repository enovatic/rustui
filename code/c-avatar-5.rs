use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar5() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="size-4">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-8">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-12">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-16">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
        </div>
    }
}
