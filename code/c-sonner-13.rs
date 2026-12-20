use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-green-500 text-white">
                                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"Payment Successful"</p>
                                <p class="text-invert-foreground/70 text-sm">
                                    "Invoice #INV-2025-0042 has been paid. $2,400.00 received."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "View Receipt"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Success Toast"
            </Button>
        </div>
    }
}
