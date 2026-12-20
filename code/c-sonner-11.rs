use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] flex-col gap-2 border p-4 shadow-lg">
                            <div class="flex items-center gap-2">
                                <span class="flex size-2 rounded-full bg-green-500" />
                                <p class="text-sm font-medium">"Deployment Successful"</p>
                            </div>
                            <div class="text-muted-foreground space-y-1 text-xs">
                                <div class="flex items-center justify-between">
                                    <span>"Environment"</span>
                                    <span class="text-foreground font-medium">"Production"</span>
                                </div>
                                <div class="flex items-center justify-between">
                                    <span>"Duration"</span>
                                    <span class="text-foreground font-medium">"42s"</span>
                                </div>
                                <div class="flex items-center justify-between">
                                    <span>"Commit"</span>
                                    <span class="text-foreground font-mono font-medium">"a1b2c3d"</span>
                                </div>
                            </div>
                            <div class="mt-1 flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="flex-1" on:click=move |_| toast::dismiss()>
                                    <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false class="size-3" attr:aria-hidden="true" />
                                    "View Logs"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1" on:click=move |_| toast::dismiss()>
                                    "Open Site"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Deployment Toast"
            </Button>
        </div>
    }
}
