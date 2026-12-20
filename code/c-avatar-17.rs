use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar17() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" class="grayscale" />
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}
