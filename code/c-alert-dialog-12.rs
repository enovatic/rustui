use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog12() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Subscription Expiring"
            </AlertDialogTrigger>
            <AlertDialogContent class="gap-0 p-0 sm:max-w-sm">
                <div class="mx-auto flex flex-col items-center justify-center gap-2 p-8">
                    <AlertDialogMedia class="bg-destructive/10 text-destructive dark:bg-destructive/20 size-12 rounded-full">
                        <Icon icon=lucide::BELL_ICON class="size-6" />
                    </AlertDialogMedia>
                    <AlertDialogTitle class="text-center">"Subscription Expiring Soon"</AlertDialogTitle>
                    <Badge variant=BadgeVariant::DestructiveLight class="font-normal">
                        "Expires in 2 days"
                    </Badge>
                </div>
                <div class="bg-muted/60 flex flex-col items-center justify-center gap-5 rounded-b-2xl p-6">
                    <AlertDialogDescription class="text-muted-foreground text-center">
                        "Your current plan will expire in 2 days. Update your payment method now to ensure uninterrupted access to your Pro features."
                    </AlertDialogDescription>
                    <AlertDialogFooter class="-mx-6 -mb-6 gap-4 self-stretch rounded-b-2xl p-6">
                        <AlertDialogCancel>"Remind Me Later"</AlertDialogCancel>
                        <AlertDialogAction on:click=move |_| open.set(false)>
                            "Update Payment"
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </div>
            </AlertDialogContent>
        </AlertDialog>
    }
}
