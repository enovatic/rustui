use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner19() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Message sent").description("Your message has been delivered.").icon(|| view! {
                        <Icon icon=lucide::SEND_ICON class="size-4" />
                }).show(); }>
                "Send Icon"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Download complete").description("design-assets.zip is ready.").icon(|| view! {
                        <Icon icon=lucide::DOWNLOAD_ICON class="size-4" />
                }).show(); }>
                "Download Icon"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-fit" on:click=move |_| { toast("Bookmark added").description("Saved to your collection.").icon(|| view! {
                        <Icon icon=lucide::BOOKMARK_ICON class="size-4" />
                }).show(); }>
                "Bookmark Icon"
            </Button>
        </div>
    }
}
