use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Message archived").description("The conversation has been moved to archive.").action("Undo", move |_| { toast::success("Action undone").show(); }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Toast with Action"
            </Button>
        </div>
    }
}
