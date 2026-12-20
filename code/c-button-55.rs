use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton55() -> impl IntoView {
    view! {
        <Button>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}
