// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/alert-dialog (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CAlertDialog3() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Default (Media)"
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia>
                        <Icon icon=lucide::BLUETOOTH_ICON />
                    </AlertDialogMedia>
                    <AlertDialogTitle>"Pair with this device?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This will allow the device to connect and share data with your current session."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction on:click=move |_| open.set(false)>"Connect"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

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

#[component]
pub fn CAlertDialog9() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Discard Changes"
            </AlertDialogTrigger>
            <AlertDialogContent class="overflow-hidden p-0! ring-0">
                <Frame class="p-px">
                    <FramePanel>
                        <div class="flex items-start gap-3">
                            <div class="rounded-full flex size-10 shrink-0 items-center justify-center border border-amber-100 bg-amber-50 text-amber-500 dark:bg-amber-950 dark:text-amber-300">
                                <Icon icon=lucide::CARD_SIM_ICON class="size-5" />
                            </div>
                            <div class="flex flex-col justify-center gap-1">
                                <AlertDialogTitle class="text-sm font-semibold">
                                    "Unsaved changes"
                                </AlertDialogTitle>
                                <AlertDialogDescription class="text-muted-foreground text-sm">
                                    "You have unsaved changes in this form. If you leave now, your progress will be lost."
                                </AlertDialogDescription>
                            </div>
                        </div>
                        <AlertDialogFooter class="mt-6 items-center gap-4 sm:justify-between">
                            <div class="flex items-center gap-2">
                                <Checkbox id="dont-ask-again" />
                                <Label html_for="dont-ask-again" class="text-muted-foreground font-normal">
                                    "Don't ask again"
                                </Label>
                            </div>
                            <div class="flex items-center gap-2">
                                <AlertDialogCancel>"Stay"</AlertDialogCancel>
                                <AlertDialogAction on:click=move |_| open.set(false)>
                                    "Discard Changes"
                                </AlertDialogAction>
                            </div>
                        </AlertDialogFooter>
                    </FramePanel>
                </Frame>
            </AlertDialogContent>
        </AlertDialog>
    }
}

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

#[component]
pub fn CAlertDialog14() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <AlertDialog open=open on_open_change=move |next| open.set(next)>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "Advanced Security Check"
            </AlertDialogTrigger>
            <AlertDialogContent class="max-w-sm! gap-0 overflow-hidden p-0">
                <div class="flex flex-col items-center justify-center gap-1.5 px-4 pt-6 pb-5 text-center">
                    <AlertDialogMedia class="size-12 rounded-full bg-green-50 text-green-500 dark:bg-green-950 dark:text-green-400">
                        <Icon icon=lucide::SHIELD_ALERT_ICON class="size-6" />
                    </AlertDialogMedia>
                    <AlertDialogTitle class="text-base font-semibold">
                        "Advanced Security Audit"
                    </AlertDialogTitle>
                    <AlertDialogDescription class="p-0 text-sm">
                        "Summary of your account status and security settings."
                    </AlertDialogDescription>
                </div>
                <div class="space-y-3 p-4">
                    <div class="border-border flex items-center justify-between rounded-md border border-dashed px-3 py-2.5">
                        <div class="flex items-center gap-2.5">
                            <div class="bg-background border-border/80 flex size-8 items-center justify-center rounded-md border shadow-xs">
                                <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                            </div>
                            <div class="flex flex-col gap-0.25">
                                <span class="text-sm font-medium">"Password Policy"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Verify strength and rotation"
                                </span>
                            </div>
                        </div>
                        <Badge variant=BadgeVariant::WarningLight>"Pending"</Badge>
                    </div>
                    <div class="border-border flex items-center justify-between rounded-md border border-dashed px-3 py-2.5">
                        <div class="flex items-center gap-2.5">
                            <div class="bg-background border-border/80 flex size-8 items-center justify-center rounded-md border shadow-xs">
                                <Icon icon=lucide::FINGERPRINT_PATTERN_ICON class="text-muted-foreground size-4" />
                            </div>
                            <div class="flex flex-col gap-0.25">
                                <span class="text-sm font-medium">"Biometric Status"</span>
                                <span class="text-muted-foreground text-xs">"Check hardware encryption"</span>
                            </div>
                        </div>
                        <Badge variant=BadgeVariant::SuccessLight>"Done"</Badge>
                    </div>
                    <div class="border-border flex items-center justify-between rounded-md border border-dashed px-3 py-2.5">
                        <div class="flex items-center gap-2.5">
                            <div class="bg-background border-border/80 flex size-8 items-center justify-center rounded-md border shadow-xs">
                                <Icon icon=lucide::KEY_SQUARE_ICON class="text-muted-foreground size-4" />
                            </div>
                            <div class="flex flex-col gap-0.25">
                                <span class="text-sm font-medium">"Active Sessions"</span>
                                <span class="text-muted-foreground text-xs">"Review connected devices"</span>
                            </div>
                        </div>
                        <Badge variant=BadgeVariant::WarningLight>"Pending"</Badge>
                    </div>
                </div>
                <AlertDialogFooter class="mx-0 mb-0 grid grid-cols-1 gap-2 p-4">
                    <AlertDialogAction variant=ButtonVariant::Default class="flex-1" on:click=move |_| open.set(false)>
                        "Start Deep Audit"
                    </AlertDialogAction>
                    <AlertDialogCancel variant=ButtonVariant::Ghost class="flex-1">
                        "Skip for now"
                    </AlertDialogCancel>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
