use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlertDialog2() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Small Alert"
            </AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogContentSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Allow accessory to connect?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Do you want to allow the USB accessory to connect to this device?"
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Don't allow"</AlertDialogCancel>
                    <AlertDialogAction on:click=move |_| open.set(false)>"Allow"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
