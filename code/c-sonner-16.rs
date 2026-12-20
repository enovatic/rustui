use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-amber-500 text-white">
                                <Icon icon=lucide::ALERT_TRIANGLE_ICON class="size-3.5" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"Session Expiring"</p>
                                <p class="text-invert-foreground/70 text-sm">
                                    "Your session will expire in 5 minutes due to inactivity."
                                </p>
                                <div class="mt-2">
                                    <Button size=ButtonSize::Xs class="border-amber-700 bg-amber-500 text-white hover:border-amber-800 hover:bg-amber-600" on:click=move |_| {
                                            toast::dismiss();
                                            toast::success("Session extended").show();
                                        }>
                                        "Extend Session"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).duration(Duration::from_secs(10)).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Warning Toast"
            </Button>
        </div>
    }
}
