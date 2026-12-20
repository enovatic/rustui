use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-start gap-3 border border-l-4 border-l-blue-500 p-4 shadow-lg">
                            <div class="text-blue-500">
                                <Icon icon=lucide::INFO_ICON decorative=false class="size-5 shrink-0" attr:aria-hidden="true" />
                            </div>
                            <div class="flex flex-1 flex-col gap-1">
                                <p class="text-sm font-semibold">"New Version Available"</p>
                                <p class="text-muted-foreground text-sm">
                                    "v2.4.0 includes performance improvements and bug fixes."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=move |_| toast::dismiss()>
                                        "Later"
                                    </Button>
                                    <Button size=ButtonSize::Xs on:click=move |_| toast::dismiss()>
                                        "Update Now"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Accent Border Toast"
            </Button>
        </div>
    }
}
