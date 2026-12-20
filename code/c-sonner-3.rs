use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner3() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Left").description("Notification appears in the top left.").position(ToastPosition::TopLeft).show(); }>
                "Top Left"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Center").description("Notification appears in the top center.").position(ToastPosition::TopCenter).show(); }>
                "Top Center"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Top Right").description("Notification appears in the top right.").position(ToastPosition::TopRight).show(); }>
                "Top Right"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Left").description("Notification appears in the bottom left.").position(ToastPosition::BottomLeft).show(); }>
                "Bottom Left"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Center").description("Notification appears in the bottom center.").position(ToastPosition::BottomCenter).show(); }>
                "Bottom Center"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Bottom Right").description("Notification appears in the bottom right.").position(ToastPosition::BottomRight).show(); }>
                "Bottom Right"
            </Button>
        </div>
    }
}
