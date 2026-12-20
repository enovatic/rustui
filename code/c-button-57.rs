use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton57() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Sm>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}
