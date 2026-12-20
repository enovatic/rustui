use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlertDialog1() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Open Alert Dialog"
            </AlertDialogTrigger>
            <AlertDialogContent class="sm:max-w-sm">
                <AlertDialogHeader class="sm:place-items-center sm:text-center">
                    <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This action cannot be undone. This will permanently delete your account and remove your data from our servers."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter class="sm:justify-center">
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction on:click=move |_| open.set(false)>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
