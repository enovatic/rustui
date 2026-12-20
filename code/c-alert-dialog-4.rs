use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlertDialog4() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Small (Media)"
            </AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogContentSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogMedia>
                        <Icon icon=lucide::BLUETOOTH_ICON />
                    </AlertDialogMedia>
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
