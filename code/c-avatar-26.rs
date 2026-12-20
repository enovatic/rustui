use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar26() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="rounded-full gap-1 pl-0.5">
            <Avatar class="border-background size-6 border-2">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}
