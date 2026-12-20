use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton58() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
            <Avatar class="size-5">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}
