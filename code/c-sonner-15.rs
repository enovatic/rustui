use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] items-start gap-3 border border-transparent p-4 shadow-lg">
                            <Avatar class="border-border/10 size-9 shrink-0 border">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col gap-1">
                                <div class="flex items-center justify-between">
                                    <p class="text-sm font-semibold">"Sarah Chen"</p>
                                    <span class="text-invert-foreground/40 text-xs">"Just now"</span>
                                </div>
                                <p class="text-invert-foreground/70 text-sm">
                                    r#"Invited you to collaborate on "Design System v2""#
                                </p>
                                <div class="mt-2 flex gap-2">
                                    <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground" on:click=move |_| toast::dismiss()>
                                        "Decline"
                                    </Button>
                                    <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600" on:click=move |_| toast::dismiss()>
                                        "Accept"
                                    </Button>
                                </div>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Invite Toast"
            </Button>
        </div>
    }
}
