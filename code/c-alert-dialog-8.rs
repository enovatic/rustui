use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog8() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Destructive, ButtonSize::Default)>
                "Deactivate Account"
            </AlertDialogTrigger>
            <AlertDialogContent>
                <div class="flex items-start gap-3 py-1">
                    <div class="bg-destructive/10 dark:bg-destructive/10 rounded-full flex size-10 shrink-0 items-center justify-center">
                        <Icon icon=lucide::CIRCLE_ALERT_ICON class="text-destructive size-5" />
                    </div>
                    <div class="flex flex-col justify-center gap-1">
                        <AlertDialogTitle class="text-sm font-semibold">
                            "Deactivate your account?"
                        </AlertDialogTitle>
                        <AlertDialogDescription class="text-muted-foreground text-sm">
                            "This will disable your account and remove your profile from all active searches."
                        </AlertDialogDescription>
                    </div>
                </div>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep My Account"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on:click=move |_| open.set(false)>
                        "Deactivate Anyway"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
