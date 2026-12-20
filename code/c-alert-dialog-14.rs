use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
