use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar32() -> impl IntoView {
    view! {
        <div class="relative w-fit">
            <Avatar class="ring-offset-background animate-pulse ring-2 ring-green-500 ring-offset-2">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <span class="border-background absolute -right-1 -bottom-1 size-3 rounded-full border-2 bg-green-500" />
        </div>
    }
}
