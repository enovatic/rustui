use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog13() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Logout"
            </AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogContentSize::Sm class="gap-0 overflow-hidden p-0 sm:max-w-sm">
                <div class="flex flex-col items-center justify-center gap-2 p-8">
                    <AlertDialogMedia class="rounded-full size-12 bg-violet-50 text-violet-500 dark:bg-violet-950 dark:text-violet-400">
                        <Icon icon=lucide::SHIELD_QUESTION_MARK_ICON class="size-6" />
                    </AlertDialogMedia>
                    <AlertDialogTitle class="text-center text-base font-semibold">
                        "Are you sure?"
                    </AlertDialogTitle>
                    <AlertDialogDescription class="p-0 text-center text-sm font-medium">
                        "You can always log in later to your account."
                    </AlertDialogDescription>
                </div>
                <AlertDialogFooter class="grid flex-none grid-cols-2 gap-0 divide-x border-t pt-0">
                    <AlertDialogCancel variant=ButtonVariant::Ghost class="border-border h-12 flex-1 rounded-none border-0 border-r p-0">
                        "No"
                    </AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Ghost class="h-12 flex-1 rounded-none border-0 p-0" on:click=move |_| open.set(false)>
                        "Yes, Logout"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
