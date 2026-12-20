use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlertDialog6() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Dialog>
            <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Open Dialog"
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Alert Dialog Example"</DialogTitle>
                    <DialogDescription>"Click the button below to open an alert dialog."</DialogDescription>
                </DialogHeader>
                <DialogFooter>
                    <AlertDialog open=open on_open_change=move |next| open.set(next)>
                        <AlertDialogTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>
                            "Open Alert Dialog"
                        </AlertDialogTrigger>
                        <AlertDialogContent size=AlertDialogContentSize::Sm>
                            <AlertDialogHeader>
                                <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                                <AlertDialogDescription>
                                    "This action cannot be undone. This will permanently delete your account and remove your data from our servers."
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                                <AlertDialogAction on:click=move |_| open.set(false)>
                                    "Continue"
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
