use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog11() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "System Update"
            </AlertDialogTrigger>
            <AlertDialogContent class="gap-0 p-0 sm:max-w-sm">
                <div class="mx-auto flex flex-col items-center justify-center gap-2 p-8">
                    <AlertDialogMedia class="bg-info/10 text-info dark:bg-info/20 size-12 rounded-full">
                        <Icon icon=lucide::SHIELD_ALERT_ICON class="size-6" />
                    </AlertDialogMedia>
                    <AlertDialogTitle class="text-center">"System Update Available!"</AlertDialogTitle>
                    <Badge variant=BadgeVariant::SuccessLight>"Release v28.1.0 (2026-01-12)"</Badge>
                </div>
                <div class="bg-muted/60 flex flex-col items-center justify-center gap-5 rounded-b-2xl p-6">
                    <AlertDialogDescription class="text-muted-foreground text-center">
                        "A new version of the application is ready. Restarting now will apply the latest security patches and features."
                    </AlertDialogDescription>
                    <AlertDialogFooter class="-mx-6 -mb-6 gap-4 self-stretch rounded-b-2xl p-6">
                        <AlertDialogCancel>"Remind Me Later"</AlertDialogCancel>
                        <AlertDialogAction on:click=move |_| open.set(false)>"Update Now"</AlertDialogAction>
                    </AlertDialogFooter>
                </div>
            </AlertDialogContent>
        </AlertDialog>
    }
}
