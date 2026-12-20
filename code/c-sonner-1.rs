use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Event has been created").show(); } variant=ButtonVariant::Outline class="w-fit">
                "Show Toast"
            </Button>
        </div>
    }
}
