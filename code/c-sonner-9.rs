use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[356px] items-start gap-3 border p-4 shadow-lg">
                            <Avatar class="size-9 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback>"AJ"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col gap-1">
                                <div class="flex items-center justify-between">
                                    <p class="text-sm font-semibold">"Alex Johnson"</p>
                                    <span class="text-muted-foreground text-xs">"2m ago"</span>
                                </div>
                                <p class="text-muted-foreground text-sm">
                                    "Hey! I've finished the design review. Let me know when you're free to discuss."
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=move |_| toast::dismiss()>
                                        "Dismiss"
                                    </Button>
                                    <Button size=ButtonSize::Xs on:click=move |_| toast::dismiss()>
                                        "Reply"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "User Message Toast"
            </Button>
        </div>
    }
}
