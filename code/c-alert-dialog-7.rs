use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog7() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Task Status"
            </AlertDialogTrigger>
            <AlertDialogContent>
                <div class="flex items-center gap-3 py-1">
                    <div class="rounded-full flex size-10 items-center justify-center bg-emerald-50 text-emerald-500 dark:bg-emerald-950 dark:text-emerald-300">
                        <Icon icon=lucide::CHECK_ICON class="size-5" />
                    </div>
                    <div class="flex flex-col justify-center gap-1">
                        <AlertDialogTitle class="text-sm font-semibold">"Task successful"</AlertDialogTitle>
                        <AlertDialogDescription class="text-muted-foreground text-sm">
                            "Your task has been completed successfully."
                        </AlertDialogDescription>
                    </div>
                </div>
                <AlertDialogFooter class="items-center gap-4 sm:justify-between">
                    <div class="flex items-center gap-2">
                        <Checkbox id="show-again" />
                        <Label html_for="show-again" class="text-muted-foreground font-normal">
                            "Don't show again"
                        </Label>
                    </div>
                    <div class="flex items-center gap-2">
                        <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                        <AlertDialogAction on:click=move |_| open.set(false)>"Confirm"</AlertDialogAction>
                    </div>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
