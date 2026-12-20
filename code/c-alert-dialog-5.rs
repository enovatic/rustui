use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog5() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Destructive, ButtonSize::Default)>
                "Delete Chat"
            </AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogContentSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-destructive/10 text-destructive dark:bg-destructive/20 dark:text-destructive">
                        <Icon icon=lucide::TRASH2_ICON />
                    </AlertDialogMedia>
                    <AlertDialogTitle>"Delete chat?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This will permanently delete this chat conversation. View"
                        {" "}
                        <a href="#" class="underline">"Settings"</a>
                        " "
                        {"to delete any memories saved during this chat."}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel variant=ButtonVariant::Ghost>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on:click=move |_| open.set(false)>
                        "Delete"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
