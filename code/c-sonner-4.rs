use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner4() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Default notification").show(); }>
                "Default"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::success("Operation completed").classes(ToastClasses { icon: "text-green-500".into(), ..ToastClasses::default() }).show(); }>
                "Success"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::error("Operation failed").classes(ToastClasses { icon: "text-destructive".into(), ..ToastClasses::default() }).show(); }>
                "Error"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::warning("Proceed with caution").classes(ToastClasses { icon: "text-yellow-500".into(), ..ToastClasses::default() }).show(); }>
                "Warning"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::info("System update available").classes(ToastClasses { icon: "text-violet-500".into(), ..ToastClasses::default() }).show(); }>
                "Info"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast::loading("Processing...").show(); }>
                "Loading"
            </Button>
        </div>
    }
}
