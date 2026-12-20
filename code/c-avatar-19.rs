use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="gap-1.5">
            <Avatar class="size-5">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=128&h=128&q=80" alt="@nick.bold" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@nick.bold"</span>
        </Button>
    }
}
