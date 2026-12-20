use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner20() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] flex-col gap-3 border p-4 shadow-lg">
                            <div class="flex items-center gap-3">
                                <div class="rounded-lg flex size-10 shrink-0 items-center justify-center bg-linear-to-br from-violet-500 to-purple-600 text-white shadow-sm">
                                    <Icon icon=lucide::LINK_ICON decorative=false class="size-5" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-1 flex-col gap-0.5">
                                    <p class="text-sm font-semibold">"Integration Connected"</p>
                                    <p class="text-muted-foreground text-xs">"workspace.slack.com"</p>
                                </div>
                                <span class="flex items-center gap-1 text-xs text-green-600">
                                    <span class="size-1.5 rounded-full bg-green-500" />
                                    "Active"
                                </span>
                            </div>
                            <Separator />
                            <div class="text-muted-foreground flex items-center justify-between text-xs">
                                <span>"Syncing 3 channels"</span>
                                <span>"Last sync: just now"</span>
                            </div>
                            <div class="flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="flex-1" on:click=move |_| toast::dismiss()>
                                    <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3" attr:aria-hidden="true" />
                                    "Configure"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1" on:click=move |_| toast::dismiss()>
                                    "Open Dashboard"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Integration Toast"
            </Button>
        </div>
    }
}
