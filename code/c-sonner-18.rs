use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner18() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast("File uploaded successfully").description("report-2025.pdf has been saved to your documents.").close_button(true).classes(ToastClasses { close_button: "left-auto! -right-4! -top-1!".into(), ..ToastClasses::default() }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Toast with Close Button"
            </Button>
        </div>
    }
}
