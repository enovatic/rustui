use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[component]
fn LoadingToast(message: &'static str) -> impl IntoView {
    view! {
        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-center gap-3 border p-4 shadow-lg">
            <Spinner class="size-4 opacity-60" />
            <p class="text-xs font-medium">{message}</p>
        </div>
    }
}

#[component]
fn SuccessToast() -> impl IntoView {
    view! {
        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-start gap-3 border p-4 shadow-lg">
            <div class="flex size-4 shrink-0 items-center justify-center rounded-full bg-green-500 text-white">
                <Icon icon=lucide::CHECK_ICON class="size-3" />
            </div>
            <div class="flex flex-1 flex-col gap-0.5">
                <p class="text-xs font-semibold">"Upload complete!"</p>
                <p class="text-muted-foreground text-xs">"3 files uploaded successfully."</p>
            </div>
        </div>
    }
}

#[component]
pub fn CSonner21() -> impl IntoView {
    let loading = |message| toast::custom(move |_| view! { <LoadingToast message=message /> }).persistent();
    let on_start = move |_| {
        let id = loading("Preparing upload...").show();
        let done = toast::custom(|_| view! { <SuccessToast /> }).duration(Duration::from_secs(4));
        let steps = [loading("Uploading files... 30%"), loading("Uploading files... 70%"), done];
        for (step, after) in steps.into_iter().zip(1..) {
            let step = step.id(id.clone());
            set_timeout(move || drop(step.show()), Duration::from_secs(after));
        }
    };
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=on_start variant=ButtonVariant::Outline class="w-fit">
                "Updatable Toast"
            </Button>
        </div>
    }
}
