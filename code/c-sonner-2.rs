use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Event has been created").description("Monday, January 3rd at 6:00pm").show(); } variant=ButtonVariant::Outline class="w-fit">
                "Show Toast with Description"
            </Button>
        </div>
    }
}
