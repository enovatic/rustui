use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar27() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Sm class="rounded-full gap-1 pl-0.5">
            <Avatar class="border-primary size-6 border">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}
