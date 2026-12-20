use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("Confirm deletion").description("This item will be permanently deleted. This action cannot be undone.").action("Delete", move |_| { toast::success("Item deleted").show(); }).cancel("Cancel", move |_| {  }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Confirm Action"
            </Button>
        </div>
    }
}
