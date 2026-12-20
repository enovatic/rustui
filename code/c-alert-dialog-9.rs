use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
